// SPDX-License-Identifier: Apache-2.0
//! Game definitions, loaded from YAML files.
//!
//! See `docs/src/games/format.md` for the full, user-facing reference.

use crate::expr::{Expr, ExprError};
use serde::de::{MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::fmt;

/// Current version of the game file format.
pub const SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct GameDef {
    #[serde(default = "default_schema")]
    pub schema: u32,
    /// Stable identifier, lower case letters, digits and `-`.
    pub slug: String,
    pub name: String,
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    /// Link to the official rules.
    #[serde(default)]
    pub rules_url: Option<String>,
    pub players: PlayerRange,
    #[serde(default)]
    pub mode: Mode,
    /// Required when `mode: teams`.
    #[serde(default)]
    pub teams: Option<TeamsDef>,
    /// Whether finished games update the players' ELO rating.
    /// Defaults to true, except for cooperative games.
    #[serde(default)]
    pub rating: Option<bool>,
    #[serde(default)]
    pub winner: WinnerRule,
    #[serde(default)]
    pub rounds: RoundsDef,
    /// Values entered once per round (the taker at Tarot, the contract...).
    #[serde(default)]
    pub round_inputs: Vec<InputDef>,
    /// Values entered for every player each round.
    #[serde(default)]
    pub player_inputs: Vec<InputDef>,
    /// Named intermediate values computed once per round, in order.
    #[serde(
        default,
        deserialize_with = "ordered_map",
        serialize_with = "ordered_map_out",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub vars: Vec<(String, String)>,
    /// Named intermediate values computed for each player, in order.
    #[serde(
        default,
        deserialize_with = "ordered_map",
        serialize_with = "ordered_map_out",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub player_vars: Vec<(String, String)>,
    /// Points a player earns in a round.
    pub score: String,
    /// Cooperative games: whether the table won, evaluated on the last round.
    #[serde(default)]
    pub outcome: Option<String>,
    /// Extra condition a best-ranked player must meet to win (e.g. `total > 0`
    /// when nobody wins if everybody scored zero).
    #[serde(default)]
    pub win_if: Option<String>,
    /// Sanity checks on a round's values; a failing rule blocks the round
    /// with its message (e.g. "the tricks must add up to the cards dealt").
    #[serde(default)]
    pub checks: Vec<CheckDef>,
    /// Tips shown while counting.
    #[serde(default)]
    pub help: Option<String>,
    /// Example games, replayed by the test suite.
    #[serde(default)]
    pub examples: Vec<Example>,
}

fn default_schema() -> u32 {
    SCHEMA_VERSION
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct PlayerRange {
    pub min: u8,
    pub max: u8,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    /// Everyone for themselves.
    #[default]
    Competitive,
    /// The table wins or loses together.
    Cooperative,
    /// Players are split into teams.
    Teams,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct TeamsDef {
    pub count: u8,
    #[serde(default)]
    pub names: Vec<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum WinnerRule {
    #[default]
    Highest,
    Lowest,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(deny_unknown_fields)]
pub struct RoundsDef {
    /// Number of rounds after which the game ends (1 = a single score sheet).
    #[serde(default)]
    pub max: Option<u32>,
    /// Condition checked after every round; true ends the game.
    #[serde(default)]
    pub end_when: Option<String>,
    /// Word used in the interface ("manche", "mission"...).
    #[serde(default)]
    pub label: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum InputKind {
    /// Whole number, entered with steppers or the keypad.
    Int,
    /// Decimal number.
    Number,
    /// Yes / no toggle.
    Bool,
    /// One value among `options`.
    Choice,
    /// One of the players (round inputs only).
    Player,
    /// One of the teams (round inputs only).
    Team,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct InputDef {
    pub key: String,
    pub label: String,
    #[serde(rename = "type")]
    pub kind: InputKind,
    #[serde(default)]
    pub min: Option<f64>,
    #[serde(default)]
    pub max: Option<f64>,
    #[serde(default)]
    pub default: Option<f64>,
    /// Quick-entry buttons, e.g. `[1, 5]` shows −5 −1 +1 +5.
    #[serde(default)]
    pub steps: Vec<f64>,
    #[serde(default)]
    pub options: Vec<ChoiceOption>,
    /// The value may be left empty (player/team inputs).
    #[serde(default)]
    pub optional: bool,
    /// Only asked when this condition holds (round scope, without vars).
    #[serde(default)]
    pub show_if: Option<String>,
    #[serde(default)]
    pub help: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CheckDef {
    /// Must be true for the round to be accepted (round scope, aggregates allowed).
    pub rule: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ChoiceOption {
    pub value: f64,
    pub label: String,
}

/// A complete example game with its expected result.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Example {
    pub name: String,
    pub players: Vec<String>,
    /// Team number (1-based) of each player, in `players` order.
    #[serde(default)]
    pub teams: Vec<u8>,
    pub rounds: Vec<ExampleRound>,
    pub expect: Expectation,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(deny_unknown_fields)]
pub struct ExampleRound {
    /// Round inputs; player inputs take a player name, team inputs a team number.
    #[serde(default)]
    pub round: BTreeMap<String, serde_norway::Value>,
    /// Player inputs, by player name.
    #[serde(default)]
    pub players: BTreeMap<String, BTreeMap<String, serde_norway::Value>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(deny_unknown_fields)]
pub struct Expectation {
    #[serde(default)]
    pub totals: BTreeMap<String, f64>,
    #[serde(default)]
    pub winners: Option<Vec<String>>,
    #[serde(default)]
    pub finished: Option<bool>,
    #[serde(default)]
    pub outcome: Option<bool>,
}

/// Deserializes a YAML mapping while keeping its order.
fn ordered_map<'de, D>(d: D) -> Result<Vec<(String, String)>, D::Error>
where
    D: Deserializer<'de>,
{
    struct V;
    impl<'de> Visitor<'de> for V {
        type Value = Vec<(String, String)>;
        fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
            f.write_str("a mapping of names to expressions")
        }
        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
            let mut out = Vec::new();
            while let Some((k, v)) = map.next_entry::<String, serde_norway::Value>()? {
                let expr = match v {
                    serde_norway::Value::String(s) => s,
                    serde_norway::Value::Number(n) => n.to_string(),
                    serde_norway::Value::Bool(b) => b.to_string(),
                    _ => {
                        return Err(serde::de::Error::custom(format!(
                            "`{k}` must be an expression"
                        )))
                    }
                };
                out.push((k, expr));
            }
            Ok(out)
        }
    }
    d.deserialize_map(V)
}

/// Serializes ordered pairs as a mapping, the shape `ordered_map` reads.
fn ordered_map_out<S: serde::Serializer>(v: &[(String, String)], s: S) -> Result<S::Ok, S::Error> {
    use serde::ser::SerializeMap;
    let mut map = s.serialize_map(Some(v.len()))?;
    for (k, e) in v {
        map.serialize_entry(k, e)?;
    }
    map.end()
}

/// Problems found while loading a game file.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum DefError {
    #[error("invalid YAML: {0}")]
    Yaml(String),
    #[error("{0}")]
    Invalid(String),
    #[error("in `{field}`: {source}")]
    Expr { field: String, source: ExprError },
}

/// Built-in values available in expressions.
pub const ROUND_BUILTINS: &[&str] = &["players", "round"];
pub const PLAYER_BUILTINS: &[&str] = &["total", "team", "position"];
pub const GAME_BUILTINS: &[&str] = &["players", "round", "max_total", "min_total"];

/// A game definition whose expressions are parsed and checked.
#[derive(Debug, Clone)]
pub struct Game {
    pub def: GameDef,
    pub(crate) vars: Vec<(String, Expr)>,
    pub(crate) player_vars: Vec<(String, Expr)>,
    pub(crate) score: Expr,
    pub(crate) outcome: Option<Expr>,
    pub(crate) end_when: Option<Expr>,
    pub(crate) win_if: Option<Expr>,
    pub(crate) checks: Vec<(Expr, String)>,
    pub(crate) show_if: BTreeMap<String, Expr>,
}

fn is_identifier(s: &str) -> bool {
    let mut chars = s.chars();
    chars.next().is_some_and(|c| c.is_ascii_lowercase())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

impl Game {
    pub fn from_yaml(src: &str) -> Result<Game, DefError> {
        let def: GameDef =
            serde_norway::from_str(src).map_err(|e| DefError::Yaml(e.to_string()))?;
        Game::new(def)
    }

    pub fn new(def: GameDef) -> Result<Game, DefError> {
        let invalid = |m: String| Err(DefError::Invalid(m));
        if def.schema != SCHEMA_VERSION {
            return invalid(format!("unsupported schema version {}", def.schema));
        }
        let slug_ok = !def.slug.is_empty()
            && def
                .slug
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        if !slug_ok {
            return invalid(format!(
                "slug `{}` must use a-z, 0-9 and `-` only",
                def.slug
            ));
        }
        if def.players.min == 0 || def.players.min > def.players.max {
            return invalid("players.min must be at least 1 and not above players.max".into());
        }
        match (def.mode, &def.teams) {
            (Mode::Teams, None) => {
                return invalid("mode `teams` requires a `teams` section".into())
            }
            (Mode::Teams, Some(t)) if t.count < 2 => {
                return invalid("teams.count must be at least 2".into())
            }
            (Mode::Teams, Some(t)) if !t.names.is_empty() && t.names.len() != t.count as usize => {
                return invalid("teams.names must list one name per team".into())
            }
            (Mode::Cooperative, _) if def.outcome.is_none() => {
                return invalid("cooperative games need an `outcome` expression".into())
            }
            _ => {}
        }
        if def.rounds.max == Some(0) {
            return invalid("rounds.max must be at least 1".into());
        }

        // Input keys: valid, unique, and coherent with their type.
        let mut keys = HashSet::new();
        for (scope, inputs) in [
            ("round_inputs", &def.round_inputs),
            ("player_inputs", &def.player_inputs),
        ] {
            for input in inputs {
                if !is_identifier(&input.key) {
                    return invalid(format!("{scope}: key `{}` must be snake_case", input.key));
                }
                if !keys.insert(input.key.clone()) {
                    return invalid(format!("duplicate input key `{}`", input.key));
                }
                if input.kind == InputKind::Choice && input.options.is_empty() {
                    return invalid(format!("choice input `{}` needs options", input.key));
                }
                if matches!(input.kind, InputKind::Player | InputKind::Team)
                    && scope == "player_inputs"
                {
                    return invalid(format!(
                        "`{}`: player and team inputs are round inputs",
                        input.key
                    ));
                }
                if input.kind == InputKind::Team && def.mode != Mode::Teams {
                    return invalid(format!("`{}`: team inputs need mode `teams`", input.key));
                }
                if let (Some(min), Some(max)) = (input.min, input.max) {
                    if min > max {
                        return invalid(format!("`{}`: min is above max", input.key));
                    }
                }
            }
        }

        let parse = |field: &str, src: &str| {
            Expr::parse(src).map_err(|source| DefError::Expr {
                field: field.to_string(),
                source,
            })
        };

        // Names visible in each scope, built up in evaluation order.
        let mut round_names: HashSet<String> =
            ROUND_BUILTINS.iter().map(|s| s.to_string()).collect();
        for input in &def.round_inputs {
            match input.kind {
                InputKind::Player | InputKind::Team => {
                    round_names.insert(format!("has_{}", input.key));
                }
                _ => {
                    round_names.insert(input.key.clone());
                }
            }
        }
        // Player-level names usable inside aggregates and per-player formulas.
        let mut player_names: HashSet<String> =
            PLAYER_BUILTINS.iter().map(|s| s.to_string()).collect();
        for input in &def.player_inputs {
            player_names.insert(input.key.clone());
        }
        for input in &def.round_inputs {
            if matches!(input.kind, InputKind::Player | InputKind::Team) {
                player_names.insert(format!("is_{}", input.key));
            }
        }

        let check = |field: &str, e: &Expr, names: &HashSet<String>| -> Result<(), DefError> {
            for v in e.variables() {
                if !names.contains(&v) {
                    return Err(DefError::Expr {
                        field: field.to_string(),
                        source: ExprError::UnknownVariable(v),
                    });
                }
            }
            Ok(())
        };

        // show_if: round scope without vars.
        let mut show_if = BTreeMap::new();
        for input in def.round_inputs.iter().chain(&def.player_inputs) {
            if let Some(src) = &input.show_if {
                let field = format!("{}.show_if", input.key);
                let e = parse(&field, src)?;
                check(&field, &e, &round_names)?;
                show_if.insert(input.key.clone(), e);
            }
        }

        // Round vars may use aggregates, so they can read player names too.
        let mut vars = Vec::new();
        for (name, src) in &def.vars {
            if !is_identifier(name) {
                return invalid(format!("var `{name}` must be snake_case"));
            }
            let field = format!("vars.{name}");
            let e = parse(&field, src)?;
            let all: HashSet<String> = round_names.union(&player_names).cloned().collect();
            check(&field, &e, &all)?;
            round_names.insert(name.clone());
            vars.push((name.clone(), e));
        }

        let mut player_scope: HashSet<String> = round_names.union(&player_names).cloned().collect();
        let mut player_vars = Vec::new();
        for (name, src) in &def.player_vars {
            if !is_identifier(name) {
                return invalid(format!("player var `{name}` must be snake_case"));
            }
            let field = format!("player_vars.{name}");
            let e = parse(&field, src)?;
            check(&field, &e, &player_scope)?;
            player_scope.insert(name.clone());
            player_vars.push((name.clone(), e));
        }

        let score = parse("score", &def.score)?;
        check("score", &score, &player_scope)?;

        let outcome = match &def.outcome {
            Some(src) => {
                let e = parse("outcome", src)?;
                let all: HashSet<String> = round_names.union(&player_names).cloned().collect();
                check("outcome", &e, &all)?;
                Some(e)
            }
            None => None,
        };

        let end_when = match &def.rounds.end_when {
            Some(src) => {
                let e = parse("rounds.end_when", src)?;
                let names: HashSet<String> = GAME_BUILTINS.iter().map(|s| s.to_string()).collect();
                check("rounds.end_when", &e, &names)?;
                if e.uses_aggregates() {
                    return invalid(
                        "rounds.end_when cannot use aggregates; use max_total/min_total".into(),
                    );
                }
                Some(e)
            }
            None => None,
        };

        let win_if = match &def.win_if {
            Some(src) => {
                let e = parse("win_if", src)?;
                let names: HashSet<String> = ["total", "players", "round"]
                    .iter()
                    .map(|s| s.to_string())
                    .collect();
                check("win_if", &e, &names)?;
                Some(e)
            }
            None => None,
        };

        let mut checks = Vec::new();
        for (i, c) in def.checks.iter().enumerate() {
            let field = format!("checks[{i}]");
            let e = parse(&field, &c.rule)?;
            let all: HashSet<String> = round_names.union(&player_names).cloned().collect();
            check(&field, &e, &all)?;
            checks.push((e, c.message.clone()));
        }

        Ok(Game {
            def,
            vars,
            player_vars,
            score,
            outcome,
            end_when,
            win_if,
            checks,
            show_if,
        })
    }

    pub fn slug(&self) -> &str {
        &self.def.slug
    }

    pub fn name(&self) -> &str {
        &self.def.name
    }

    /// Whether finished games of this kind update ELO ratings.
    pub fn rated(&self) -> bool {
        self.def
            .rating
            .unwrap_or(self.def.mode != Mode::Cooperative)
    }

    pub fn input(&self, key: &str) -> Option<&InputDef> {
        self.def
            .round_inputs
            .iter()
            .chain(&self.def.player_inputs)
            .find(|i| i.key == key)
    }

    /// Label for a team number (1-based).
    pub fn team_name(&self, team: u8) -> String {
        self.def
            .teams
            .as_ref()
            .and_then(|t| t.names.get(usize::from(team).wrapping_sub(1)).cloned())
            .unwrap_or_else(|| format!("Équipe {team}"))
    }
}
