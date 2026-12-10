// SPDX-License-Identifier: Apache-2.0
//! Replays the example games embedded in a game file.
//!
//! Every game file must ship at least one example: a full game with its
//! expected totals and winners. The test suite replays them all, so a broken
//! formula is caught before it reaches players.

use crate::engine::{RoundEntry, Seat};
use crate::game::{Example, Game, InputKind};
use std::collections::BTreeMap;

fn number(v: &serde_norway::Value) -> Option<f64> {
    match v {
        serde_norway::Value::Number(n) => n.as_f64(),
        serde_norway::Value::Bool(b) => Some(f64::from(u8::from(*b))),
        _ => None,
    }
}

impl Game {
    fn example_entries(&self, ex: &Example) -> Result<(Vec<Seat>, Vec<RoundEntry>), String> {
        let seats: Vec<Seat> = ex
            .players
            .iter()
            .enumerate()
            .map(|(i, name)| Seat {
                name: name.clone(),
                team: ex.teams.get(i).copied(),
            })
            .collect();
        let seat_index = |name: &str| {
            ex.players
                .iter()
                .position(|p| p == name)
                .ok_or_else(|| format!("unknown player `{name}`"))
        };
        let mut entries = Vec::new();
        for (r, round) in ex.rounds.iter().enumerate() {
            let mut entry = RoundEntry {
                round: BTreeMap::new(),
                players: vec![BTreeMap::new(); seats.len()],
            };
            for (key, value) in &round.round {
                let input = self
                    .def
                    .round_inputs
                    .iter()
                    .find(|i| &i.key == key)
                    .ok_or_else(|| format!("round {}: unknown round input `{key}`", r + 1))?;
                let v = match (input.kind, value) {
                    (InputKind::Player, serde_norway::Value::String(name)) => {
                        seat_index(name)? as f64
                    }
                    (_, v) => number(v)
                        .ok_or_else(|| format!("round {}: `{key}` is not a number", r + 1))?,
                };
                entry.round.insert(key.clone(), v);
            }
            for (name, values) in &round.players {
                let p = seat_index(name)?;
                for (key, value) in values {
                    let v = number(value)
                        .ok_or_else(|| format!("round {}: {name}.{key} is not a number", r + 1))?;
                    entry.players[p].insert(key.clone(), v);
                }
            }
            entries.push(entry);
        }
        Ok((seats, entries))
    }

    /// Replays one example and compares the result with its expectation.
    pub fn run_example(&self, ex: &Example) -> Result<(), String> {
        let (seats, entries) = self.example_entries(ex)?;
        let s = self
            .standings(&seats, &entries)
            .map_err(|e| e.to_string())?;
        let mut problems = Vec::new();
        for (name, expected) in &ex.expect.totals {
            let p = ex.players.iter().position(|n| n == name);
            match p {
                Some(p) if (s.totals[p] - expected).abs() < 1e-6 => {}
                Some(p) => problems.push(format!(
                    "{name}: total {} (expected {expected})",
                    s.totals[p]
                )),
                None => problems.push(format!("unknown player `{name}` in expect.totals")),
            }
        }
        if let Some(expected) = &ex.expect.winners {
            let mut got: Vec<&str> = s.winners.iter().map(|&i| ex.players[i].as_str()).collect();
            let mut want: Vec<&str> = expected.iter().map(String::as_str).collect();
            got.sort_unstable();
            want.sort_unstable();
            if got != want {
                problems.push(format!("winners {got:?} (expected {want:?})"));
            }
        }
        if let Some(f) = ex.expect.finished {
            if f != s.finished {
                problems.push(format!("finished = {} (expected {f})", s.finished));
            }
        }
        if let Some(o) = ex.expect.outcome {
            if Some(o) != s.outcome {
                problems.push(format!("outcome = {:?} (expected {o})", s.outcome));
            }
        }
        if problems.is_empty() {
            Ok(())
        } else {
            Err(format!("example `{}`: {}", ex.name, problems.join("; ")))
        }
    }

    /// Replays every example of the game.
    pub fn run_examples(&self) -> Result<usize, String> {
        for ex in &self.def.examples {
            self.run_example(ex)?;
        }
        Ok(self.def.examples.len())
    }
}
