// SPDX-License-Identifier: Apache-2.0
//! Every game file shipped in `games/` must load, and every example game it
//! contains must produce the expected totals and winners.

use score_core::Catalog;
use std::path::PathBuf;

fn games_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../games")
}

#[test]
fn every_game_file_is_valid() {
    let (_, errors) = Catalog::load_dir(&games_dir()).expect("games directory");
    let report: Vec<String> = errors
        .iter()
        .map(|e| format!("{}: {}", e.file, e.error))
        .collect();
    assert!(
        report.is_empty(),
        "invalid game files:\n{}",
        report.join("\n")
    );
}

#[test]
fn every_game_has_examples_that_pass() {
    let (catalog, _) = Catalog::load_dir(&games_dir()).expect("games directory");
    assert!(!catalog.is_empty(), "no game found");
    let mut failures = Vec::new();
    for game in catalog.iter() {
        if game.def.examples.is_empty() {
            failures.push(format!("{}: no example game", game.slug()));
            continue;
        }
        if let Err(e) = game.run_examples() {
            failures.push(format!("{}: {e}", game.slug()));
        }
    }
    assert!(
        failures.is_empty(),
        "failing games:\n{}",
        failures.join("\n")
    );
}

#[test]
fn every_game_has_players_and_a_name_in_french() {
    let (catalog, _) = Catalog::load_dir(&games_dir()).expect("games directory");
    for game in catalog.iter() {
        assert!(
            !game.name().trim().is_empty(),
            "{}: empty name",
            game.slug()
        );
        for input in game.def.round_inputs.iter().chain(&game.def.player_inputs) {
            assert!(
                !input.label.trim().is_empty(),
                "{}.{}: empty label",
                game.slug(),
                input.key
            );
        }
    }
}

#[test]
fn game_definitions_survive_a_json_round_trip() {
    // The server sends definitions to the browser as JSON.
    let (catalog, _) = Catalog::load_dir(&games_dir()).expect("games directory");
    for game in catalog.iter() {
        let json = serde_json::to_string(&game.def).expect("serialize");
        let back: score_core::GameDef = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(back, game.def, "{}", game.slug());
    }
}
