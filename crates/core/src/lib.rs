// SPDX-License-Identifier: Apache-2.0
//! Score It game engine.
//!
//! Pure logic, shared by the server and the browser: no I/O except
//! [`Catalog::load_dir`].

pub mod elo;
pub mod engine;
mod examples;
pub mod expr;
pub mod game;

pub use engine::{RoundEntry, RoundScore, Seat, Standing};
pub use game::{CheckDef, DefError, Game, GameDef, InputDef, InputKind, Mode, WinnerRule};

use std::collections::BTreeMap;
use std::path::Path;

/// Every game known to the application, by slug.
#[derive(Debug, Clone, Default)]
pub struct Catalog {
    games: BTreeMap<String, Game>,
}

/// A game file that could not be loaded.
#[derive(Debug, Clone, PartialEq)]
pub struct LoadError {
    pub file: String,
    pub error: String,
}

impl Catalog {
    /// Loads every `*.yaml` / `*.yml` file of a directory. Files whose name
    /// starts with `_` are skipped. Invalid files are reported, not fatal, so
    /// that one broken file does not take the whole catalog down.
    pub fn load_dir(dir: &Path) -> std::io::Result<(Catalog, Vec<LoadError>)> {
        let mut catalog = Catalog::default();
        let mut errors = Vec::new();
        let mut paths: Vec<_> = std::fs::read_dir(dir)?
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| matches!(p.extension().and_then(|e| e.to_str()), Some("yaml" | "yml")))
            .filter(|p| {
                !p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.starts_with('_'))
            })
            .collect();
        paths.sort();
        for path in paths {
            let file = path.display().to_string();
            let loaded = read_bounded(&path)
                .and_then(|src| Game::from_yaml(&src).map_err(|e| e.to_string()));
            match loaded {
                Ok(game) => {
                    if let Err(error) = catalog.insert(game) {
                        errors.push(LoadError { file, error });
                    }
                }
                Err(error) => errors.push(LoadError { file, error }),
            }
        }
        Ok((catalog, errors))
    }

    /// Adds a game; fails if the slug is already taken.
    pub fn insert(&mut self, game: Game) -> Result<(), String> {
        let slug = game.slug().to_string();
        if self.games.contains_key(&slug) {
            return Err(format!("duplicate slug `{slug}`"));
        }
        self.games.insert(slug, game);
        Ok(())
    }

    /// Adds a game, replacing any game with the same slug.
    pub fn replace(&mut self, game: Game) {
        self.games.insert(game.slug().to_string(), game);
    }

    pub fn get(&self, slug: &str) -> Option<&Game> {
        self.games.get(slug)
    }

    pub fn iter(&self) -> impl Iterator<Item = &Game> {
        self.games.values()
    }

    pub fn len(&self) -> usize {
        self.games.len()
    }

    pub fn is_empty(&self) -> bool {
        self.games.is_empty()
    }

    /// Games whose name, slug or tags contain `query` (accents ignored).
    pub fn search(&self, query: &str) -> Vec<&Game> {
        let q = fold(query.trim());
        self.games
            .values()
            .filter(|g| {
                q.is_empty()
                    || fold(&g.def.name).contains(&q)
                    || g.def.slug.contains(&q)
                    || g.def.tags.iter().any(|t| fold(t).contains(&q))
            })
            .collect()
    }
}

/// Lower case, without French accents, for forgiving search.
pub fn fold(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'à' | 'â' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' => 'i',
            'ô' | 'ö' => 'o',
            'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            other => other,
        })
        .collect()
}

/// Largest game file accepted; the biggest real one is a few kilobytes.
pub const MAX_GAME_FILE: u64 = 256 * 1024;

fn read_bounded(path: &Path) -> Result<String, String> {
    use std::io::Read;
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut src = String::new();
    file.take(MAX_GAME_FILE + 1)
        .read_to_string(&mut src)
        .map_err(|e| e.to_string())?;
    if src.len() as u64 > MAX_GAME_FILE {
        return Err(format!("file larger than {} KiB", MAX_GAME_FILE / 1024));
    }
    Ok(src)
}
