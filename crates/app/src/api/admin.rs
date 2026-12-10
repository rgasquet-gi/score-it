// SPDX-License-Identifier: Apache-2.0
//! Administration dashboard.

use crate::model::AdminStats;
use leptos::prelude::*;

#[cfg(feature = "ssr")]
use crate::backend::{auth, db_error, state};

#[server(endpoint = "get_admin_stats")]
pub async fn get_admin_stats() -> Result<AdminStats, ServerFnError> {
    let state = state()?;
    auth::require_admin().await?;
    let (users, users_30, matches, matches_30): (i64, i64, i64, i64) = sqlx::query_as(
        "SELECT (SELECT count(*) FROM users), \
                (SELECT count(*) FROM users WHERE created_at > now() - interval '30 days'), \
                (SELECT count(*) FROM matches WHERE status = 'finished'), \
                (SELECT count(*) FROM matches WHERE status = 'finished' AND finished_at > now() - interval '30 days')",
    )
    .fetch_one(&state.db)
    .await
    .map_err(db_error)?;
    let top_games: Vec<(String, i64)> = sqlx::query_as(
        "SELECT game_slug, count(*) FROM matches WHERE status = 'finished' GROUP BY game_slug ORDER BY 2 DESC LIMIT 10",
    )
    .fetch_all(&state.db)
    .await
    .map_err(db_error)?;
    let missing_games: Vec<(String, i64)> = sqlx::query_as(
        "SELECT query, count::bigint FROM missing_game_searches ORDER BY count DESC, last_at DESC LIMIT 20",
    )
    .fetch_all(&state.db)
    .await
    .map_err(db_error)?;
    let catalog_errors = state
        .catalog_errors
        .read()
        .map(|e| e.clone())
        .unwrap_or_default();
    Ok(AdminStats {
        users,
        users_last_30_days: users_30,
        matches,
        matches_last_30_days: matches_30,
        top_games,
        missing_games,
        catalog_errors,
    })
}
