// SPDX-License-Identifier: Apache-2.0
//! Turns entered values into round scores, totals, rankings and winners.

use crate::expr::{Aggregate, Expr, ExprError, Scope, Value};
use crate::game::{Game, InputDef, InputKind, Mode, WinnerRule};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A player sitting at the table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Seat {
    pub name: String,
    /// Team number (1-based) in team games.
    #[serde(default)]
    pub team: Option<u8>,
}

impl Seat {
    pub fn new(name: impl Into<String>) -> Self {
        Seat {
            name: name.into(),
            team: None,
        }
    }
}

/// Values entered for one round.
///
/// Player inputs hold a seat index, team inputs a team number. A missing
/// value means "not entered": the input's default (or 0) is used.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RoundEntry {
    #[serde(default)]
    pub round: BTreeMap<String, f64>,
    /// One map per seat, in seat order.
    #[serde(default)]
    pub players: Vec<BTreeMap<String, f64>>,
}

/// Result of one round.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RoundScore {
    pub scores: Vec<f64>,
    /// Cooperative games: whether the table won this round.
    pub outcome: Option<bool>,
}

/// Where a game stands after the entered rounds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Standing {
    pub rounds: Vec<RoundScore>,
    pub totals: Vec<f64>,
    /// Competition ranking (1, 1, 3...): ties share a rank.
    pub ranks: Vec<u32>,
    /// Seats with rank 1 (cooperative: everyone if the table won).
    pub winners: Vec<usize>,
    /// True when the game's end condition is met.
    pub finished: bool,
    pub outcome: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum EngineError {
    #[error("{0}")]
    Expr(#[from] ExprError),
    #[error("{0}")]
    Input(String),
}

struct RoundCtx<'a> {
    game: &'a Game,
    seats: &'a [Seat],
    round_no: u32,
    entry: &'a RoundEntry,
    totals_before: &'a [f64],
    vars: Vec<(String, f64)>,
    player_vars: Option<Vec<Vec<(String, f64)>>>,
}

impl RoundCtx<'_> {
    fn round_input(&self, input: &InputDef) -> f64 {
        self.entry
            .round
            .get(&input.key)
            .copied()
            .or(input.default)
            .unwrap_or(0.0)
    }

    fn player(&self, p: usize) -> PlayerScope<'_> {
        PlayerScope { ctx: self, p }
    }

    fn aggregate_over(
        &self,
        kind: Aggregate,
        arg: &Expr,
        skip: Option<usize>,
    ) -> Result<Value, ExprError> {
        let mut values = Vec::with_capacity(self.seats.len());
        for q in 0..self.seats.len() {
            if Some(q) == skip {
                continue;
            }
            values.push(arg.eval(&self.player(q))?);
        }
        let nums = values.iter().map(|v| v.as_num());
        Ok(Value::Num(match kind {
            Aggregate::SumOf | Aggregate::OthersSum => nums.sum(),
            Aggregate::CountOf => values.iter().filter(|v| v.as_bool()).count() as f64,
            Aggregate::MinOf | Aggregate::OthersMin => nums.fold(f64::INFINITY, f64::min),
            Aggregate::MaxOf | Aggregate::OthersMax => nums.fold(f64::NEG_INFINITY, f64::max),
        }))
        .map(|v| match v {
            // No player to compare with: behave as 0 rather than infinity.
            Value::Num(n) if n.is_infinite() => Value::Num(0.0),
            other => other,
        })
    }
}

impl Scope for RoundCtx<'_> {
    fn var(&self, name: &str) -> Option<Value> {
        match name {
            "players" => return Some(Value::Num(self.seats.len() as f64)),
            "round" => return Some(Value::Num(f64::from(self.round_no))),
            _ => {}
        }
        if let Some((_, v)) = self.vars.iter().rev().find(|(n, _)| n == name) {
            return Some(Value::Num(*v));
        }
        for input in &self.game.def.round_inputs {
            match input.kind {
                InputKind::Player | InputKind::Team => {
                    if name.strip_prefix("has_") == Some(input.key.as_str()) {
                        return Some(Value::Bool(self.entry.round.contains_key(&input.key)));
                    }
                }
                InputKind::Bool => {
                    if name == input.key {
                        return Some(Value::Bool(self.round_input(input) != 0.0));
                    }
                }
                _ => {
                    if name == input.key {
                        return Some(Value::Num(self.round_input(input)));
                    }
                }
            }
        }
        None
    }

    fn aggregate(&self, kind: Aggregate, arg: &Expr) -> Result<Value, ExprError> {
        match kind {
            Aggregate::OthersSum | Aggregate::OthersMin | Aggregate::OthersMax => Err(
                ExprError::AggregateUnavailable(format!("{kind:?} outside a player formula")),
            ),
            _ => self.aggregate_over(kind, arg, None),
        }
    }
}

struct PlayerScope<'a> {
    ctx: &'a RoundCtx<'a>,
    p: usize,
}

impl Scope for PlayerScope<'_> {
    fn var(&self, name: &str) -> Option<Value> {
        let ctx = self.ctx;
        let seat = &ctx.seats[self.p];
        match name {
            "total" => {
                return Some(Value::Num(
                    ctx.totals_before.get(self.p).copied().unwrap_or(0.0),
                ))
            }
            "team" => return Some(Value::Num(f64::from(seat.team.unwrap_or(0)))),
            "position" => return Some(Value::Num((self.p + 1) as f64)),
            _ => {}
        }
        if let Some(pvars) = &ctx.player_vars {
            if let Some((_, v)) = pvars[self.p].iter().rev().find(|(n, _)| n == name) {
                return Some(Value::Num(*v));
            }
        }
        for input in &ctx.game.def.player_inputs {
            if input.key == name {
                let v = ctx
                    .entry
                    .players
                    .get(self.p)
                    .and_then(|m| m.get(name).copied())
                    .or(input.default)
                    .unwrap_or(0.0);
                return Some(if input.kind == InputKind::Bool {
                    Value::Bool(v != 0.0)
                } else {
                    Value::Num(v)
                });
            }
        }
        if let Some(key) = name.strip_prefix("is_") {
            if let Some(input) = ctx.game.def.round_inputs.iter().find(|i| i.key == key) {
                let chosen = ctx.entry.round.get(key).copied();
                return Some(Value::Bool(match (input.kind, chosen) {
                    (InputKind::Player, Some(v)) => v.round() as usize == self.p,
                    (InputKind::Team, Some(v)) => seat.team.map(f64::from) == Some(v.round()),
                    _ => false,
                }));
            }
        }
        ctx.var(name)
    }

    fn aggregate(&self, kind: Aggregate, arg: &Expr) -> Result<Value, ExprError> {
        let skip = matches!(
            kind,
            Aggregate::OthersSum | Aggregate::OthersMin | Aggregate::OthersMax
        )
        .then_some(self.p);
        self.ctx.aggregate_over(kind, arg, skip)
    }
}

struct GameScope {
    players: usize,
    rounds: usize,
    totals: Vec<f64>,
}

impl Scope for GameScope {
    fn var(&self, name: &str) -> Option<Value> {
        let fold = |init: f64, f: fn(f64, f64) -> f64| self.totals.iter().copied().fold(init, f);
        Some(Value::Num(match name {
            "players" => self.players as f64,
            "round" => self.rounds as f64,
            "max_total" if self.totals.is_empty() => 0.0,
            "min_total" if self.totals.is_empty() => 0.0,
            "max_total" => fold(f64::NEG_INFINITY, f64::max),
            "min_total" => fold(f64::INFINITY, f64::min),
            _ => return None,
        }))
    }
}

struct WinScope {
    total: f64,
    players: usize,
    rounds: usize,
}

impl Scope for WinScope {
    fn var(&self, name: &str) -> Option<Value> {
        Some(Value::Num(match name {
            "total" => self.total,
            "players" => self.players as f64,
            "round" => self.rounds as f64,
            _ => return None,
        }))
    }
}

fn clean(n: f64) -> f64 {
    // Avoid -0 and floating noise such as 41.99999999.
    let r = (n * 1e6).round() / 1e6;
    if r == 0.0 {
        0.0
    } else {
        r
    }
}

impl Game {
    /// Checks the table before a game starts.
    pub fn check_seats(&self, seats: &[Seat]) -> Result<(), EngineError> {
        let range = self.def.players;
        let n = seats.len();
        if n < usize::from(range.min) || n > usize::from(range.max) {
            return Err(EngineError::Input(format!(
                "{} se joue de {} à {} joueurs",
                self.def.name, range.min, range.max
            )));
        }
        if self.def.mode == Mode::Teams {
            let count = self.def.teams.as_ref().map_or(0, |t| t.count);
            for seat in seats {
                match seat.team {
                    Some(t) if t >= 1 && t <= count => {}
                    _ => {
                        return Err(EngineError::Input(format!(
                            "{} n'a pas d'équipe",
                            seat.name
                        )))
                    }
                }
            }
        }
        Ok(())
    }

    /// Whether an input is asked in this round.
    pub fn is_visible(&self, key: &str, seats: &[Seat], round_no: u32, entry: &RoundEntry) -> bool {
        let Some(cond) = self.show_if.get(key) else {
            return true;
        };
        let totals = vec![0.0; seats.len()];
        let ctx = RoundCtx {
            game: self,
            seats,
            round_no,
            entry,
            totals_before: &totals,
            vars: Vec::new(),
            player_vars: None,
        };
        cond.eval_bool(&ctx).unwrap_or(true)
    }

    fn check_value(&self, input: &InputDef, v: f64, seats: &[Seat]) -> Result<(), EngineError> {
        let bad = |m: String| Err(EngineError::Input(format!("{} : {m}", input.label)));
        if !v.is_finite() {
            return bad("valeur invalide".into());
        }
        if let Some(min) = input.min {
            if v < min {
                return bad(format!("minimum {min}"));
            }
        }
        if let Some(max) = input.max {
            if v > max {
                return bad(format!("maximum {max}"));
            }
        }
        match input.kind {
            InputKind::Int | InputKind::Player | InputKind::Team if v.fract() != 0.0 => {
                bad("nombre entier attendu".into())
            }
            InputKind::Bool if v != 0.0 && v != 1.0 => bad("oui ou non attendu".into()),
            InputKind::Choice if !input.options.iter().any(|o| (o.value - v).abs() < 1e-9) => {
                bad("choix inconnu".into())
            }
            InputKind::Player if v < 0.0 || v as usize >= seats.len() => {
                bad("joueur inconnu".into())
            }
            InputKind::Team => {
                let count = self.def.teams.as_ref().map_or(0, |t| t.count);
                if v < 1.0 || v > f64::from(count) {
                    return bad("équipe inconnue".into());
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }

    /// Validates the values of a round, as the interface would before saving.
    pub fn check_entry(
        &self,
        seats: &[Seat],
        round_no: u32,
        entry: &RoundEntry,
    ) -> Result<(), EngineError> {
        for input in &self.def.round_inputs {
            let visible = self.is_visible(&input.key, seats, round_no, entry);
            match entry.round.get(&input.key) {
                Some(v) => self.check_value(input, *v, seats)?,
                None if visible
                    && !input.optional
                    && input.default.is_none()
                    && matches!(
                        input.kind,
                        InputKind::Player | InputKind::Team | InputKind::Choice
                    ) =>
                {
                    return Err(EngineError::Input(format!(
                        "{} : à renseigner",
                        input.label
                    )));
                }
                None => {}
            }
        }
        if entry.players.len() > seats.len() {
            return Err(EngineError::Input("plus de saisies que de joueurs".into()));
        }
        for values in &entry.players {
            for (key, v) in values {
                let Some(input) = self.def.player_inputs.iter().find(|i| &i.key == key) else {
                    return Err(EngineError::Input(format!("champ inconnu `{key}`")));
                };
                self.check_value(input, *v, seats)?;
            }
        }
        for key in entry.round.keys() {
            if !self.def.round_inputs.iter().any(|i| &i.key == key) {
                return Err(EngineError::Input(format!("champ inconnu `{key}`")));
            }
        }
        Ok(())
    }

    /// Scores one round. `round_no` starts at 1.
    pub fn score_round(
        &self,
        seats: &[Seat],
        round_no: u32,
        totals_before: &[f64],
        entry: &RoundEntry,
    ) -> Result<RoundScore, EngineError> {
        self.check_entry(seats, round_no, entry)?;
        let mut ctx = RoundCtx {
            game: self,
            seats,
            round_no,
            entry,
            totals_before,
            vars: Vec::new(),
            player_vars: None,
        };
        for (name, e) in &self.vars {
            let v = e.eval_num(&ctx)?;
            ctx.vars.push((name.clone(), v));
        }
        for (rule, message) in &self.checks {
            if !rule.eval_bool(&ctx)? {
                return Err(EngineError::Input(message.clone()));
            }
        }
        if !self.player_vars.is_empty() {
            // Computed in steps so that a player var can aggregate earlier ones.
            let mut all: Vec<Vec<(String, f64)>> = vec![Vec::new(); seats.len()];
            for (name, e) in &self.player_vars {
                ctx.player_vars = Some(all.clone());
                let mut column = Vec::with_capacity(seats.len());
                for p in 0..seats.len() {
                    column.push(e.eval_num(&ctx.player(p))?);
                }
                for (p, v) in column.into_iter().enumerate() {
                    all[p].push((name.clone(), v));
                }
            }
            ctx.player_vars = Some(all);
        }
        let mut scores = Vec::with_capacity(seats.len());
        for p in 0..seats.len() {
            scores.push(clean(self.score.eval_num(&ctx.player(p))?));
        }
        let outcome = match &self.outcome {
            Some(e) => Some(e.eval_bool(&ctx)?),
            None => None,
        };
        Ok(RoundScore { scores, outcome })
    }

    /// Replays every round and returns totals, ranks and winners.
    pub fn standings(
        &self,
        seats: &[Seat],
        entries: &[RoundEntry],
    ) -> Result<Standing, EngineError> {
        self.check_seats(seats)?;
        let mut totals = vec![0.0; seats.len()];
        let mut rounds = Vec::with_capacity(entries.len());
        for (i, entry) in entries.iter().enumerate() {
            let r = self.score_round(seats, i as u32 + 1, &totals, entry)?;
            for (t, s) in totals.iter_mut().zip(&r.scores) {
                *t = clean(*t + s);
            }
            rounds.push(r);
        }

        let played = entries.len();
        let mut finished = self.def.rounds.max.is_some_and(|m| played >= m as usize);
        if let Some(e) = &self.end_when {
            if played > 0 {
                let scope = GameScope {
                    players: seats.len(),
                    rounds: played,
                    totals: totals.clone(),
                };
                finished |= e.eval_bool(&scope)?;
            }
        }

        let outcome = rounds.last().and_then(|r| r.outcome);
        let (ranks, winners) = if self.def.mode == Mode::Cooperative {
            let won = outcome == Some(true);
            (
                vec![1; seats.len()],
                if won {
                    (0..seats.len()).collect()
                } else {
                    Vec::new()
                },
            )
        } else {
            let (ranks, mut winners) = rank(&totals, self.def.winner);
            if let Some(cond) = &self.win_if {
                let mut kept = Vec::new();
                for &w in &winners {
                    let scope = WinScope {
                        total: totals[w],
                        players: seats.len(),
                        rounds: played,
                    };
                    if cond.eval_bool(&scope)? {
                        kept.push(w);
                    }
                }
                winners = kept;
            }
            (ranks, winners)
        };

        Ok(Standing {
            rounds,
            totals,
            ranks,
            winners,
            finished,
            outcome,
        })
    }
}

/// Competition ranking: equal totals share a rank and the next rank is skipped.
pub fn rank(totals: &[f64], rule: WinnerRule) -> (Vec<u32>, Vec<usize>) {
    let better = |a: f64, b: f64| match rule {
        WinnerRule::Highest => a > b + 1e-9,
        WinnerRule::Lowest => a < b - 1e-9,
    };
    let ranks: Vec<u32> = totals
        .iter()
        .map(|&t| 1 + totals.iter().filter(|&&o| better(o, t)).count() as u32)
        .collect();
    let winners = if totals.is_empty() {
        Vec::new()
    } else {
        ranks
            .iter()
            .enumerate()
            .filter(|(_, &r)| r == 1)
            .map(|(i, _)| i)
            .collect()
    };
    (ranks, winners)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranks_share_ties() {
        let (ranks, winners) = rank(&[10.0, 30.0, 30.0, 5.0], WinnerRule::Highest);
        assert_eq!(ranks, vec![3, 1, 1, 4]);
        assert_eq!(winners, vec![1, 2]);
        let (ranks, winners) = rank(&[10.0, 30.0, 30.0, 5.0], WinnerRule::Lowest);
        assert_eq!(ranks, vec![2, 3, 3, 1]);
        assert_eq!(winners, vec![3]);
    }

    fn seats(n: usize) -> Vec<Seat> {
        (0..n).map(|i| Seat::new(format!("P{i}"))).collect()
    }

    fn entry(points: &[f64]) -> RoundEntry {
        RoundEntry {
            round: BTreeMap::new(),
            players: points
                .iter()
                .map(|p| BTreeMap::from([("points".to_string(), *p)]))
                .collect(),
        }
    }

    const SUM_GAME: &str = r#"
slug: sum
name: Sum
players: { min: 2, max: 4 }
winner: lowest
rounds: { end_when: "max_total >= 100" }
player_inputs:
  - { key: points, label: Points, type: int, min: -20, max: 200 }
score: "points"
"#;

    #[test]
    fn totals_accumulate_and_end_condition_triggers() {
        let g = Game::from_yaml(SUM_GAME).unwrap();
        let s = g
            .standings(
                &seats(3),
                &[entry(&[40.0, 10.0, 60.0]), entry(&[30.0, 5.0, 45.0])],
            )
            .unwrap();
        assert_eq!(s.totals, vec![70.0, 15.0, 105.0]);
        assert_eq!(s.winners, vec![1]);
        assert!(s.finished);
    }

    #[test]
    fn rejects_out_of_range_values_and_seat_counts() {
        let g = Game::from_yaml(SUM_GAME).unwrap();
        assert!(g
            .standings(&seats(3), &[entry(&[400.0, 1.0, 1.0])])
            .is_err());
        assert!(g.standings(&seats(3), &[entry(&[1.5, 1.0, 1.0])]).is_err());
        assert!(g.standings(&seats(5), &[]).is_err());
    }

    #[test]
    fn others_aggregates_exclude_the_player() {
        let yaml = r#"
slug: agg
name: Agg
players: { min: 2, max: 4 }
player_inputs:
  - { key: points, label: Points, type: int }
score: "points - others_min(points) + sum_of(points) * 0"
"#;
        let g = Game::from_yaml(yaml).unwrap();
        let r = g
            .score_round(&seats(3), 1, &[0.0; 3], &entry(&[5.0, 2.0, 9.0]))
            .unwrap();
        assert_eq!(r.scores, vec![3.0, -3.0, 7.0]);
    }
}
