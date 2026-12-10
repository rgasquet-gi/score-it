// SPDX-License-Identifier: Apache-2.0
//! Loads the game catalog and reloads it when the files change.
//!
//! `GAMES_DIR` may list several directories separated by `:`, e.g. the
//! bundled catalog plus a mounted directory of extra games. A slug defined in
//! a later directory replaces the same slug from an earlier one.

use app::backend::AppState;
use score_core::Catalog;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

pub fn dirs(spec: &Path) -> Vec<PathBuf> {
    spec.to_string_lossy()
        .split(':')
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .collect()
}

pub fn load(spec: &Path) -> Result<(Catalog, Vec<String>), String> {
    let mut merged = Catalog::default();
    let mut errors = Vec::new();
    for dir in dirs(spec) {
        if !dir.is_dir() {
            errors.push(format!("{}: not a directory", dir.display()));
            continue;
        }
        let (catalog, errs) = Catalog::load_dir(&dir)
            .map_err(|e| format!("cannot read games directory {}: {e}", dir.display()))?;
        errors.extend(errs.into_iter().map(|e| format!("{}: {}", e.file, e.error)));
        for game in catalog.iter() {
            merged.replace(game.clone());
        }
    }
    for e in &errors {
        tracing::error!("invalid game file: {e}");
    }
    Ok((merged, errors))
}

/// Names and modification times of the files: changes when a file is added,
/// removed or edited (including ConfigMap updates, which swap a symlink).
fn fingerprint(spec: &Path) -> Vec<(String, Option<SystemTime>)> {
    let mut out = Vec::new();
    for dir in dirs(spec) {
        if let Ok(it) = std::fs::read_dir(&dir) {
            for e in it.filter_map(Result::ok) {
                let path = e.path();
                let modified = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
                out.push((path.display().to_string(), modified));
            }
        }
    }
    out.sort();
    out
}

/// Polls the directories every 15 seconds and swaps the catalog when they change.
pub fn watch(state: AppState, spec: PathBuf) {
    tokio::spawn(async move {
        let mut last = fingerprint(&spec);
        let mut tick = tokio::time::interval(Duration::from_secs(15));
        loop {
            tick.tick().await;
            let now = fingerprint(&spec);
            if now == last {
                continue;
            }
            last = now;
            match load(&spec) {
                Ok((catalog, errors)) => {
                    tracing::info!(games = catalog.len(), "game catalog reloaded");
                    if let Ok(mut c) = state.catalog.write() {
                        *c = catalog;
                    }
                    if let Ok(mut e) = state.catalog_errors.write() {
                        *e = errors;
                    }
                }
                Err(e) => tracing::error!("{e}"),
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_directories() {
        assert_eq!(
            dirs(Path::new("/app/games:/extra")),
            vec![PathBuf::from("/app/games"), PathBuf::from("/extra")]
        );
    }
}
