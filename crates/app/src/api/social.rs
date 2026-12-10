// SPDX-License-Identifier: Apache-2.0
//! Friends, leaderboards, badges, statistics and the yearly recap.

use crate::model::{BadgeView, Friends, GameStat, LeaderboardRow, PlayerCard, Recap};
use leptos::prelude::*;
use uuid::Uuid;

#[cfg(feature = "ssr")]
use crate::backend::{auth, badges, db_error, state, user_error};

#[cfg(feature = "ssr")]
#[derive(sqlx::FromRow)]
struct CardRow {
    id: Uuid,
    display_name: String,
    avatar: String,
    rating: Option<i32>,
}

#[cfg(feature = "ssr")]
impl From<CardRow> for PlayerCard {
    fn from(r: CardRow) -> Self {
        PlayerCard {
            id: r.id,
            display_name: r.display_name,
            avatar: r.avatar,
            rating: r.rating.unwrap_or(score_core::elo::INITIAL_RATING),
        }
    }
}

#[server(endpoint = "list_friends")]
pub async fn list_friends() -> Result<Friends, ServerFnError> {
    let state = state()?;
    let me = auth::require_user().await?;
    let rows: Vec<(String, Uuid, String, String, Option<i32>)> = sqlx::query_as(
        "SELECT CASE WHEN f.status = 'accepted' THEN 'friend' \
                     WHEN f.addressee_id = $1 THEN 'incoming' ELSE 'outgoing' END, \
                u.id, u.display_name, u.avatar, r.rating \
         FROM friendships f \
         JOIN users u ON u.id = CASE WHEN f.requester_id = $1 THEN f.addressee_id ELSE f.requester_id END \
         LEFT JOIN ratings r ON r.user_id = u.id AND r.game_slug = '*' \
         WHERE f.requester_id = $1 OR f.addressee_id = $1 \
         ORDER BY lower(u.display_name)",
    )
    .bind(me.id)
    .fetch_all(&state.db)
    .await
    .map_err(db_error)?;
    let mut out = Friends {
        friends: vec![],
        incoming: vec![],
        outgoing: vec![],
    };
    for (kind, id, display_name, avatar, rating) in rows {
        let card = PlayerCard {
            id,
            display_name,
            avatar,
            rating: rating.unwrap_or(1200),
        };
        match kind.as_str() {
            "friend" => out.friends.push(card),
            "incoming" => out.incoming.push(card),
            _ => out.outgoing.push(card),
        }
    }
    Ok(out)
}

/// Finds public players by display name (at least 2 characters).
#[server(endpoint = "search_players")]
pub async fn search_players(query: String) -> Result<Vec<PlayerCard>, ServerFnError> {
    let state = state()?;
    let me = auth::require_user().await?;
    let q = query.trim();
    if q.chars().count() < 2 {
        return Ok(Vec::new());
    }
    // Escape LIKE wildcards so that "%" does not list everyone.
    let pattern = format!(
        "{}%",
        q.to_lowercase()
            .replace('\\', "\\\\")
            .replace('%', "\\%")
            .replace('_', "\\_")
    );
    let rows: Vec<CardRow> = sqlx::query_as(
        "SELECT u.id, u.display_name, u.avatar, r.rating FROM users u \
         LEFT JOIN ratings r ON r.user_id = u.id AND r.game_slug = '*' \
         WHERE u.is_public AND u.id <> $1 AND lower(u.display_name) LIKE $2 \
         ORDER BY lower(u.display_name) LIMIT 20",
    )
    .bind(me.id)
    .bind(pattern)
    .fetch_all(&state.db)
    .await
    .map_err(db_error)?;
    Ok(rows.into_iter().map(Into::into).collect())
}

/// Sends a friend request, or accepts the one already received from that player.
#[server(endpoint = "add_friend")]
pub async fn add_friend(user_id: Uuid) -> Result<(), ServerFnError> {
    let state = state()?;
    let me = auth::require_user().await?;
    if user_id == me.id {
        return Err(user_error("Vous ne pouvez pas vous ajouter vous-même."));
    }
    let accepted = sqlx::query(
        "UPDATE friendships SET status = 'accepted' WHERE requester_id = $2 AND addressee_id = $1",
    )
    .bind(me.id)
    .bind(user_id)
    .execute(&state.db)
    .await
    .map_err(db_error)?;
    if accepted.rows_affected() > 0 {
        return Ok(());
    }
    let exists: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM users WHERE id = $1)")
        .bind(user_id)
        .fetch_one(&state.db)
        .await
        .map_err(db_error)?;
    if !exists {
        return Err(user_error("Joueur introuvable."));
    }
    sqlx::query("INSERT INTO friendships (requester_id, addressee_id) VALUES ($1, $2) ON CONFLICT DO NOTHING")
        .bind(me.id)
        .bind(user_id)
        .execute(&state.db)
        .await
        .map_err(db_error)?;
    Ok(())
}

/// Removes a friend, declines a request or cancels one.
#[server(endpoint = "remove_friend")]
pub async fn remove_friend(user_id: Uuid) -> Result<(), ServerFnError> {
    let state = state()?;
    let me = auth::require_user().await?;
    sqlx::query(
        "DELETE FROM friendships WHERE (requester_id = $1 AND addressee_id = $2) \
                                    OR (requester_id = $2 AND addressee_id = $1)",
    )
    .bind(me.id)
    .bind(user_id)
    .execute(&state.db)
    .await
    .map_err(db_error)?;
    Ok(())
}

/// ELO ranking among friends (`friends_only`) or all public players, overall
/// (`game_slug` = None) or for one game.
#[server(endpoint = "leaderboard")]
pub async fn leaderboard(
    game_slug: Option<String>,
    friends_only: bool,
) -> Result<Vec<LeaderboardRow>, ServerFnError> {
    let state = state()?;
    let me = auth::require_user().await?;
    let slug = game_slug.unwrap_or_else(|| "*".into());
    let rows: Vec<(Uuid, String, String, i32, i32, i32)> = sqlx::query_as(
        "SELECT u.id, u.display_name, u.avatar, r.rating, r.games_played, r.wins \
         FROM ratings r JOIN users u ON u.id = r.user_id \
         WHERE r.game_slug = $2 AND ( \
           u.id = $1 OR ( \
             CASE WHEN $3 THEN u.id IN ( \
               SELECT CASE WHEN requester_id = $1 THEN addressee_id ELSE requester_id END \
               FROM friendships WHERE status = 'accepted' AND (requester_id = $1 OR addressee_id = $1)) \
             ELSE u.is_public END)) \
         ORDER BY r.rating DESC, r.wins DESC LIMIT 100",
    )
    .bind(me.id)
    .bind(&slug)
    .bind(friends_only)
    .fetch_all(&state.db)
    .await
    .map_err(db_error)?;
    let mut out = Vec::with_capacity(rows.len());
    let mut last: Option<i32> = None;
    let mut rank = 0;
    for (i, (id, display_name, avatar, rating, games_played, wins)) in rows.into_iter().enumerate()
    {
        if last != Some(rating) {
            rank = i as u32 + 1;
            last = Some(rating);
        }
        out.push(LeaderboardRow {
            rank,
            is_me: id == me.id,
            player: PlayerCard {
                id,
                display_name,
                avatar,
                rating,
            },
            games_played,
            wins,
        });
    }
    Ok(out)
}

#[server(endpoint = "my_badges")]
pub async fn my_badges() -> Result<Vec<BadgeView>, ServerFnError> {
    let state = state()?;
    let me = auth::require_user().await?;
    badges::list(&state.db, me.id).await
}

/// Games played and won, per game.
#[server(endpoint = "my_stats")]
pub async fn my_stats() -> Result<Vec<GameStat>, ServerFnError> {
    let state = state()?;
    let me = auth::require_user().await?;
    let rows: Vec<(String, i64, i64, Option<i32>)> = sqlx::query_as(
        "SELECT m.game_slug, count(*), count(*) FILTER (WHERE mp.is_winner), r.rating \
         FROM match_players mp JOIN matches m ON m.id = mp.match_id AND m.status = 'finished' \
         LEFT JOIN ratings r ON r.user_id = mp.user_id AND r.game_slug = m.game_slug \
         WHERE mp.user_id = $1 GROUP BY m.game_slug, r.rating ORDER BY count(*) DESC",
    )
    .bind(me.id)
    .fetch_all(&state.db)
    .await
    .map_err(db_error)?;
    let catalog = state.catalog();
    Ok(rows
        .into_iter()
        .map(|(slug, played, wins, rating)| GameStat {
            game_name: catalog
                .get(&slug)
                .map_or_else(|| slug.clone(), |g| g.name().to_string()),
            game_slug: slug,
            played,
            wins,
            rating,
        })
        .collect())
}

/// The year in review.
#[server(endpoint = "yearly_recap")]
pub async fn yearly_recap(year: i32) -> Result<Recap, ServerFnError> {
    let state = state()?;
    let me = auth::require_user().await?;
    if !(2000..=2100).contains(&year) {
        return Err(user_error("Année invalide."));
    }
    #[derive(sqlx::FromRow)]
    struct Row {
        games_played: i64,
        wins: i64,
        distinct_games: i64,
        rating_change: i64,
        favourite_game: Option<String>,
        top_partner: Option<String>,
    }
    let row: Row = sqlx::query_as(
        "WITH mine AS ( \
           SELECT m.id, m.game_slug, m.started_at, mp.is_winner, mp.rating_delta FROM match_players mp \
           JOIN matches m ON m.id = mp.match_id AND m.status = 'finished' \
           WHERE mp.user_id = $1 AND extract(year FROM m.started_at) = $2) \
         SELECT count(*) AS games_played, \
                count(*) FILTER (WHERE is_winner) AS wins, \
                count(DISTINCT game_slug) AS distinct_games, \
                coalesce(sum(rating_delta), 0)::bigint AS rating_change, \
                (SELECT game_slug FROM mine GROUP BY game_slug ORDER BY count(*) DESC LIMIT 1) AS favourite_game, \
                (SELECT coalesce(u.display_name, o.guest_name) FROM mine \
                   JOIN match_players o ON o.match_id = mine.id AND o.user_id IS DISTINCT FROM $1 \
                   LEFT JOIN users u ON u.id = o.user_id \
                   GROUP BY 1 ORDER BY count(*) DESC LIMIT 1) AS top_partner \
         FROM mine",
    )
    .bind(me.id)
    .bind(f64::from(year))
    .fetch_one(&state.db)
    .await
    .map_err(db_error)?;
    let wins_in_order: Vec<bool> = sqlx::query_scalar(
        "SELECT mp.is_winner FROM match_players mp JOIN matches m ON m.id = mp.match_id AND m.status = 'finished' \
         WHERE mp.user_id = $1 AND extract(year FROM m.started_at) = $2 ORDER BY m.started_at",
    )
    .bind(me.id)
    .bind(f64::from(year))
    .fetch_all(&state.db)
    .await
    .map_err(db_error)?;
    let best_streak = wins_in_order
        .iter()
        .fold((0i64, 0i64), |(best, cur), w| {
            if *w {
                (best.max(cur + 1), cur + 1)
            } else {
                (best, 0)
            }
        })
        .0;
    let catalog = state.catalog();
    Ok(Recap {
        year,
        games_played: row.games_played,
        wins: row.wins,
        distinct_games: row.distinct_games,
        favourite_game: row
            .favourite_game
            .map(|s| catalog.get(&s).map_or(s.clone(), |g| g.name().to_string())),
        top_partner: row.top_partner,
        best_streak,
        rating_change: row.rating_change,
    })
}
