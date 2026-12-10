// SPDX-License-Identifier: Apache-2.0
//! The game catalog, collections and recommendations.

use crate::model::GameCard;
use leptos::prelude::*;
use score_core::GameDef;

#[cfg(feature = "ssr")]
use crate::backend::{auth, db_error, state, user_error};

#[cfg(feature = "ssr")]
async fn collection(
    db: &sqlx::PgPool,
    user: Option<uuid::Uuid>,
) -> Result<Vec<(String, String)>, ServerFnError> {
    let Some(user) = user else {
        return Ok(Vec::new());
    };
    sqlx::query_as("SELECT game_slug, kind FROM collections WHERE user_id = $1")
        .bind(user)
        .fetch_all(db)
        .await
        .map_err(db_error)
}

#[cfg(feature = "ssr")]
fn card(g: &score_core::Game, coll: &[(String, String)]) -> GameCard {
    let has = |kind: &str| coll.iter().any(|(s, k)| s == g.slug() && k == kind);
    GameCard {
        slug: g.slug().to_string(),
        name: g.name().to_string(),
        category: g.def.category.clone(),
        min_players: g.def.players.min,
        max_players: g.def.players.max,
        lowest_wins: g.def.winner == score_core::WinnerRule::Lowest,
        cooperative: g.def.mode == score_core::Mode::Cooperative,
        favorite: has("favorite"),
        owned: has("owned"),
    }
}

/// Searches the catalog. With `record_missing`, a search without result is
/// recorded so the team knows which games to add (not for every keystroke).
#[server(endpoint = "search_games")]
pub async fn search_games(
    query: String,
    record_missing: bool,
) -> Result<Vec<GameCard>, ServerFnError> {
    let state = state()?;
    let me = auth::current_user().await?;
    let coll = collection(&state.db, me.as_ref().map(|m| m.id)).await?;
    let query: String = query.chars().take(64).collect();
    let mut cards: Vec<GameCard> = {
        let catalog = state.catalog();
        catalog
            .search(&query)
            .into_iter()
            .map(|g| card(g, &coll))
            .collect()
    };
    cards.sort_by(|a, b| {
        b.favorite
            .cmp(&a.favorite)
            .then_with(|| a.name.cmp(&b.name))
    });
    let q = score_core::fold(query.trim());
    if record_missing && cards.is_empty() && q.chars().count() >= 3 {
        sqlx::query(
            "INSERT INTO missing_game_searches (query) VALUES ($1) \
             ON CONFLICT (query) DO UPDATE SET count = missing_game_searches.count + 1, last_at = now()",
        )
        .bind(&q)
        .execute(&state.db)
        .await
        .map_err(db_error)?;
    }
    Ok(cards)
}

/// The games of a collection ("favorite", "owned" or "wishlist").
#[server(endpoint = "my_games")]
pub async fn my_games(kind: String) -> Result<Vec<GameCard>, ServerFnError> {
    let state = state()?;
    let me = auth::require_user().await?;
    let coll = collection(&state.db, Some(me.id)).await?;
    let catalog = state.catalog();
    Ok(coll
        .iter()
        .filter(|(_, k)| *k == kind)
        .filter_map(|(slug, _)| catalog.get(slug))
        .map(|g| card(g, &coll))
        .collect())
}

#[server(endpoint = "game_definition")]
pub async fn game_definition(slug: String) -> Result<GameDef, ServerFnError> {
    let state = state()?;
    let catalog = state.catalog();
    catalog
        .get(&slug)
        .map(|g| g.def.clone())
        .ok_or_else(|| user_error("Jeu introuvable."))
}

/// Adds or removes a game from a collection; returns the new state.
#[server(endpoint = "toggle_collection")]
pub async fn toggle_collection(slug: String, kind: String) -> Result<bool, ServerFnError> {
    let state = state()?;
    let me = auth::require_user().await?;
    if !["favorite", "owned", "wishlist"].contains(&kind.as_str()) {
        return Err(user_error("Collection inconnue."));
    }
    if state.catalog().get(&slug).is_none() {
        return Err(user_error("Jeu introuvable."));
    }
    let removed =
        sqlx::query("DELETE FROM collections WHERE user_id = $1 AND game_slug = $2 AND kind = $3")
            .bind(me.id)
            .bind(&slug)
            .bind(&kind)
            .execute(&state.db)
            .await
            .map_err(db_error)?;
    if removed.rows_affected() > 0 {
        return Ok(false);
    }
    sqlx::query("INSERT INTO collections (user_id, game_slug, kind) VALUES ($1, $2, $3)")
        .bind(me.id)
        .bind(&slug)
        .bind(&kind)
        .execute(&state.db)
        .await
        .map_err(db_error)?;
    Ok(true)
}

/// Games the user has not played yet, ranked by how many tags they share
/// with the games the user and their friends play, own or like.
#[server(endpoint = "recommendations")]
pub async fn recommendations() -> Result<Vec<GameCard>, ServerFnError> {
    let state = state()?;
    let me = auth::require_user().await?;
    let weights: Vec<(String, i64)> = sqlx::query_as(
        "WITH friends AS ( \
           SELECT CASE WHEN requester_id = $1 THEN addressee_id ELSE requester_id END AS id \
           FROM friendships WHERE status = 'accepted' AND (requester_id = $1 OR addressee_id = $1)) \
         SELECT game_slug, sum(w)::bigint FROM ( \
           SELECT m.game_slug, 3 AS w FROM match_players mp JOIN matches m ON m.id = mp.match_id WHERE mp.user_id = $1 \
           UNION ALL SELECT game_slug, 4 FROM collections WHERE user_id = $1 AND kind IN ('favorite', 'owned') \
           UNION ALL SELECT m.game_slug, 1 FROM match_players mp JOIN matches m ON m.id = mp.match_id \
             WHERE mp.user_id IN (SELECT id FROM friends) \
         ) t GROUP BY game_slug",
    )
    .bind(me.id)
    .fetch_all(&state.db)
    .await
    .map_err(db_error)?;
    let played: Vec<String> = sqlx::query_scalar(
        "SELECT DISTINCT m.game_slug FROM match_players mp JOIN matches m ON m.id = mp.match_id WHERE mp.user_id = $1",
    )
    .bind(me.id)
    .fetch_all(&state.db)
    .await
    .map_err(db_error)?;
    let coll = collection(&state.db, Some(me.id)).await?;
    let catalog = state.catalog();
    let mut tag_weight = std::collections::HashMap::<String, i64>::new();
    for (slug, w) in &weights {
        if let Some(g) = catalog.get(slug) {
            for t in &g.def.tags {
                *tag_weight.entry(t.clone()).or_default() += w;
            }
        }
    }
    let mut scored: Vec<(i64, GameCard)> = catalog
        .iter()
        .filter(|g| !played.contains(&g.def.slug))
        .map(|g| {
            (
                g.def
                    .tags
                    .iter()
                    .map(|t| tag_weight.get(t).copied().unwrap_or(0))
                    .sum(),
                card(g, &coll),
            )
        })
        .collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.name.cmp(&b.1.name)));
    Ok(scored.into_iter().take(8).map(|(_, c)| c).collect())
}
