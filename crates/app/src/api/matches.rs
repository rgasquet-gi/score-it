// SPDX-License-Identifier: Apache-2.0
//! Starting, counting and finishing games; history.

use crate::model::{MatchSummary, MatchView, SeatInput};
use leptos::prelude::*;
use score_core::RoundEntry;
use uuid::Uuid;

#[cfg(feature = "ssr")]
use crate::backend::{auth, db_error, matches, state, user_error};

/// Most rounds a game can hold; protects the server from absurd payloads.
pub const MAX_ROUNDS: usize = 500;

#[server(endpoint = "start_match", input = leptos::server_fn::codec::Json)]
pub async fn start_match(game_slug: String, seats: Vec<SeatInput>) -> Result<Uuid, ServerFnError> {
    let state = state()?;
    let me = auth::require_user().await?;
    let game = matches::game_for(&state, &game_slug)?;

    // Registered seats must be the user or one of their friends.
    let friends: Vec<Uuid> = sqlx::query_scalar(
        "SELECT CASE WHEN requester_id = $1 THEN addressee_id ELSE requester_id END \
         FROM friendships WHERE status = 'accepted' AND (requester_id = $1 OR addressee_id = $1)",
    )
    .bind(me.id)
    .fetch_all(&state.db)
    .await
    .map_err(db_error)?;
    let mut engine_seats = Vec::with_capacity(seats.len());
    let mut seen = Vec::new();
    for s in &seats {
        match (&s.user_id, &s.guest_name) {
            (Some(u), None) => {
                if *u != me.id && !friends.contains(u) {
                    return Err(user_error("Vous ne pouvez inviter que vos amis."));
                }
                if seen.contains(u) {
                    return Err(user_error("Un joueur ne peut occuper qu'une place."));
                }
                seen.push(*u);
                engine_seats.push(score_core::Seat {
                    name: u.to_string(),
                    team: s.team,
                });
            }
            (None, Some(name)) => {
                let name = crate::backend::auth::validate_display_name(name)
                    .map_err(|_| user_error("Nom d'invité invalide (2 à 32 caractères)."))?;
                engine_seats.push(score_core::Seat { name, team: s.team });
            }
            _ => return Err(user_error("Chaque place est un ami ou un invité.")),
        }
    }
    game.check_seats(&engine_seats)
        .map_err(|e| user_error(e.to_string()))?;

    let id = Uuid::new_v4();
    let mut tx = state.db.begin().await.map_err(db_error)?;
    sqlx::query("INSERT INTO matches (id, game_slug, owner_id) VALUES ($1, $2, $3)")
        .bind(id)
        .bind(&game_slug)
        .bind(me.id)
        .execute(&mut *tx)
        .await
        .map_err(db_error)?;
    for (i, (s, e)) in seats.iter().zip(&engine_seats).enumerate() {
        sqlx::query(
            "INSERT INTO match_players (match_id, seat, user_id, guest_name, team) VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(id)
        .bind(i as i16)
        .bind(s.user_id)
        .bind(s.user_id.is_none().then(|| e.name.clone()))
        .bind(s.team.map(i16::from))
        .execute(&mut *tx)
        .await
        .map_err(db_error)?;
    }
    tx.commit().await.map_err(db_error)?;
    Ok(id)
}

#[server(endpoint = "get_match")]
pub async fn get_match(id: Uuid) -> Result<MatchView, ServerFnError> {
    let state = state()?;
    let me = auth::require_user().await?;
    let rec = matches::load(&state, id, &me).await?;
    matches::view(&state, &rec, &me)
}

/// Replaces round `index` (or appends when `index` is the number of rounds).
///
/// JSON encoded: URL encoding drops the empty value maps of players who
/// entered nothing, which would shift the following players' values.
#[server(endpoint = "save_round", input = leptos::server_fn::codec::Json)]
pub async fn save_round(
    id: Uuid,
    index: usize,
    entry: RoundEntry,
) -> Result<MatchView, ServerFnError> {
    let state = state()?;
    let me = auth::require_user().await?;
    let mut rec = matches::load(&state, id, &me).await?;
    if rec.owner_id != me.id || rec.status != crate::model::MatchStatus::Playing {
        return Err(user_error(
            "Seul l'organisateur peut modifier une partie en cours.",
        ));
    }
    let mut rounds = rec.rounds.clone();
    match index.cmp(&rounds.len()) {
        std::cmp::Ordering::Less => rounds[index] = entry,
        std::cmp::Ordering::Equal if rounds.len() < MAX_ROUNDS => rounds.push(entry),
        _ => return Err(user_error("Manche invalide.")),
    }
    matches::save_rounds(&state, &rec, &rounds).await?;
    rec.rounds = rounds;
    matches::view(&state, &rec, &me)
}

#[server(endpoint = "delete_round")]
pub async fn delete_round(id: Uuid, index: usize) -> Result<MatchView, ServerFnError> {
    let state = state()?;
    let me = auth::require_user().await?;
    let mut rec = matches::load(&state, id, &me).await?;
    if rec.owner_id != me.id || rec.status != crate::model::MatchStatus::Playing {
        return Err(user_error(
            "Seul l'organisateur peut modifier une partie en cours.",
        ));
    }
    if index >= rec.rounds.len() {
        return Err(user_error("Manche invalide."));
    }
    let mut rounds = rec.rounds.clone();
    rounds.remove(index);
    matches::save_rounds(&state, &rec, &rounds).await?;
    rec.rounds = rounds;
    matches::view(&state, &rec, &me)
}

#[server(endpoint = "finish_match")]
pub async fn finish_match(id: Uuid) -> Result<MatchView, ServerFnError> {
    let state = state()?;
    let me = auth::require_user().await?;
    let rec = matches::load(&state, id, &me).await?;
    if rec.owner_id != me.id {
        return Err(user_error("Seul l'organisateur peut terminer la partie."));
    }
    matches::finish(&state, &rec).await?;
    let rec = matches::load(&state, id, &me).await?;
    matches::view(&state, &rec, &me)
}

#[server(endpoint = "abandon_match")]
pub async fn abandon_match(id: Uuid) -> Result<(), ServerFnError> {
    let state = state()?;
    let me = auth::require_user().await?;
    sqlx::query("UPDATE matches SET status = 'abandoned' WHERE id = $1 AND owner_id = $2 AND status = 'playing'")
        .bind(id)
        .bind(me.id)
        .execute(&state.db)
        .await
        .map_err(db_error)?;
    Ok(())
}

#[cfg(feature = "ssr")]
#[derive(sqlx::FromRow)]
struct HistoryRow {
    id: Uuid,
    game_slug: String,
    status: String,
    started_at: chrono::DateTime<chrono::Utc>,
    players: Vec<String>,
    winners: Vec<String>,
    my_rank: Option<i32>,
}

/// Games the user organised or played, newest first, optionally filtered.
#[server(endpoint = "history")]
pub async fn history(
    game_slug: Option<String>,
    from: Option<chrono::NaiveDate>,
    to: Option<chrono::NaiveDate>,
    with_player: Option<Uuid>,
    page: u32,
) -> Result<Vec<MatchSummary>, ServerFnError> {
    let state = state()?;
    let me = auth::require_user().await?;
    let rows: Vec<HistoryRow> = sqlx::query_as(
        "SELECT m.id, m.game_slug, m.status, m.started_at, \
           array_agg(coalesce(u.display_name, mp.guest_name, 'Ancien joueur') ORDER BY mp.seat) AS players, \
           coalesce(array_agg(coalesce(u.display_name, mp.guest_name, 'Ancien joueur')) \
             FILTER (WHERE mp.is_winner), '{}') AS winners, \
           max(mp.rank) FILTER (WHERE mp.user_id = $1) AS my_rank \
         FROM matches m \
         JOIN match_players mp ON mp.match_id = m.id \
         LEFT JOIN users u ON u.id = mp.user_id \
         WHERE (m.owner_id = $1 OR EXISTS (SELECT 1 FROM match_players x WHERE x.match_id = m.id AND x.user_id = $1)) \
           AND m.status <> 'abandoned' \
           AND ($2::text IS NULL OR m.game_slug = $2) \
           AND ($3::date IS NULL OR m.started_at >= $3) \
           AND ($4::date IS NULL OR m.started_at < $4 + 1) \
           AND ($5::uuid IS NULL OR EXISTS (SELECT 1 FROM match_players y WHERE y.match_id = m.id AND y.user_id = $5)) \
         GROUP BY m.id ORDER BY m.started_at DESC LIMIT 30 OFFSET $6",
    )
    .bind(me.id)
    .bind(game_slug)
    .bind(from)
    .bind(to)
    .bind(with_player)
    .bind(i64::from(page.min(1000)) * 30)
    .fetch_all(&state.db)
    .await
    .map_err(db_error)?;
    let catalog = state.catalog();
    Ok(rows
        .into_iter()
        .map(|r| MatchSummary {
            game_name: catalog
                .get(&r.game_slug)
                .map_or_else(|| r.game_slug.clone(), |g| g.name().to_string()),
            id: r.id,
            game_slug: r.game_slug,
            status: crate::model::MatchStatus::parse(&r.status),
            started_at: r.started_at,
            players: r.players,
            winners: r.winners,
            my_rank: r.my_rank,
        })
        .collect())
}
