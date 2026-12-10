// SPDX-License-Identifier: Apache-2.0
//! Loads the game catalog and reloads it when the files change.

use app::backend::AppState;
use score_core::Catalog;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

pub fn load(dir: &Path) -> Result<(Catalog, Vec<String>), String> {
    let (catalog, errors) = Catalog::load_dir(dir)
        .map_err(|e| format!("cannot read games directory {}: {e}", dir.display()))?;
    let errors: Vec<String> = errors
        .into_iter()
        .map(|e| format!("{}: {}", e.file, e.error))
        .collect();
    for e in &errors {
        tracing::error!("invalid game file: {e}");
    }
    Ok((catalog, errors))
}

/// Names and modification times of the files: changes when a file is added,
/// removed or edited (including ConfigMap updates, which swap a symlink).
fn fingerprint(dir: &Path) -> Vec<(String, Option<SystemTime>)> {
    let mut out: Vec<_> = std::fs::read_dir(dir)
        .map(|it| {
            it.filter_map(Result::ok)
                .map(|e| {
                    let path = e.path();
                    let modified = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
                    (path.display().to_string(), modified)
                })
                .collect()
        })
        .unwrap_or_default();
    out.sort();
    out
}

/// Polls the directory every 15 seconds and swaps the catalog when it changes.
pub fn watch(state: AppState, dir: PathBuf) {
    tokio::spawn(async move {
        let mut last = fingerprint(&dir);
        let mut tick = tokio::time::interval(Duration::from_secs(15));
        loop {
            tick.tick().await;
            let now = fingerprint(&dir);
            if now == last {
                continue;
            }
            last = now;
            match load(&dir) {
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
