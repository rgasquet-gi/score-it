// SPDX-License-Identifier: Apache-2.0
//! Loading, checking and finishing games.

use super::{badges, db_error, user_error, AppState};
use crate::model::{MatchStatus, MatchView, Me, SeatView};
use chrono::{DateTime, Utc};
use leptos::prelude::ServerFnError;
use score_core::{elo, Game, RoundEntry, Seat};
use uuid::Uuid;

pub struct MatchRecord {
    pub id: Uuid,
    pub game_slug: String,
    pub owner_id: Uuid,
    pub status: MatchStatus,
    pub rounds: Vec<RoundEntry>,
    pub started_at: DateTime<Utc>,
    pub seats: Vec<SeatView>,
}

impl MatchRecord {
    pub fn seats_for_engine(&self) -> Vec<Seat> {
        self.seats
            .iter()
            .map(|s| Seat {
                name: s.name.clone(),
                team: s.team,
            })
            .collect()
    }

    pub fn is_seated(&self, user: Uuid) -> bool {
        self.seats.iter().any(|s| s.user_id == Some(user))
    }
}

#[derive(sqlx::FromRow)]
struct MatchRow {
    id: Uuid,
    game_slug: String,
    owner_id: Uuid,
    status: String,
    rounds: sqlx::types::Json<Vec<RoundEntry>>,
    started_at: DateTime<Utc>,
}

#[derive(sqlx::FromRow)]
struct SeatRow {
    seat: i16,
    user_id: Option<Uuid>,
    guest_name: Option<String>,
    display_name: Option<String>,
    avatar: Option<String>,
    team: Option<i16>,
    rating_delta: Option<i32>,
}

/// Loads a game and checks that `me` may see it (owner or seated player).
/// An unknown id and a forbidden one give the same answer, so ids cannot be
/// probed.
pub async fn load(state: &AppState, id: Uuid, me: &Me) -> Result<MatchRecord, ServerFnError> {
    let not_found = || user_error("Partie introuvable.");
    let row: MatchRow = sqlx::query_as(
        "SELECT id, game_slug, owner_id, status, rounds, started_at FROM matches WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(&state.db)
    .await
    .map_err(db_error)?
    .ok_or_else(not_found)?;
    let seats: Vec<SeatRow> = sqlx::query_as(
        "SELECT mp.seat, mp.user_id, mp.guest_name, u.display_name, u.avatar, mp.team, mp.rating_delta \
         FROM match_players mp LEFT JOIN users u ON u.id = mp.user_id \
         WHERE mp.match_id = $1 ORDER BY mp.seat",
    )
    .bind(id)
    .fetch_all(&state.db)
    .await
    .map_err(db_error)?;
    let record = MatchRecord {
        id: row.id,
        game_slug: row.game_slug,
        owner_id: row.owner_id,
        status: MatchStatus::parse(&row.status),
        rounds: row.rounds.0,
        started_at: row.started_at,
        seats: seats
            .into_iter()
            .map(|s| SeatView {
                seat: s.seat as u8,
                name: s
                    .display_name
                    .or(s.guest_name)
                    .unwrap_or_else(|| "Ancien joueur".into()),
                user_id: s.user_id,
                avatar: s.avatar,
                team: s.team.map(|t| t as u8),
                rating_delta: s.rating_delta,
            })
            .collect(),
    };
    if record.owner_id != me.id && !record.is_seated(me.id) {
        return Err(not_found());
    }
    Ok(record)
}

pub fn game_for(state: &AppState, slug: &str) -> Result<Game, ServerFnError> {
    state
        .catalog()
        .get(slug)
        .cloned()
        .ok_or_else(|| user_error("Ce jeu n'est plus disponible."))
}

pub fn view(state: &AppState, rec: &MatchRecord, me: &Me) -> Result<MatchView, ServerFnError> {
    let game = game_for(state, &rec.game_slug)?;
    let standing = game
        .standings(&rec.seats_for_engine(), &rec.rounds)
        .map_err(|e| user_error(e.to_string()))?;
    Ok(MatchView {
        id: rec.id,
        game: game.def.clone(),
        seats: rec.seats.clone(),
        rounds: rec.rounds.clone(),
        standing,
        status: rec.status,
        can_edit: rec.owner_id == me.id && rec.status == MatchStatus::Playing,
        started_at: rec.started_at,
    })
}

/// Saves the rounds of a game in progress, after checking them.
pub async fn save_rounds(
    state: &AppState,
    rec: &MatchRecord,
    rounds: &[RoundEntry],
) -> Result<(), ServerFnError> {
    let game = game_for(state, &rec.game_slug)?;
    game.standings(&rec.seats_for_engine(), rounds)
        .map_err(|e| user_error(e.to_string()))?;
    sqlx::query("UPDATE matches SET rounds = $2 WHERE id = $1 AND status = 'playing'")
        .bind(rec.id)
        .bind(sqlx::types::Json(rounds))
        .execute(&state.db)
        .await
        .map_err(db_error)?;
    Ok(())
}

/// Closes a game: stores totals and ranks, updates ratings and badges.
pub async fn finish(state: &AppState, rec: &MatchRecord) -> Result<(), ServerFnError> {
    let game = game_for(state, &rec.game_slug)?;
    if rec.rounds.is_empty() {
        return Err(user_error(
            "Saisissez au moins une manche avant de terminer.",
        ));
    }
    let standing = game
        .standings(&rec.seats_for_engine(), &rec.rounds)
        .map_err(|e| user_error(e.to_string()))?;

    let mut tx = state.db.begin().await.map_err(db_error)?;
    // Lock the row: finishing twice must not count ratings twice.
    let status: Option<String> =
        sqlx::query_scalar("SELECT status FROM matches WHERE id = $1 FOR UPDATE")
            .bind(rec.id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(db_error)?;
    if status.as_deref() != Some("playing") {
        return Err(user_error("Cette partie est déjà terminée."));
    }

    // Ratings: only registered players, ranked among themselves.
    let registered: Vec<(usize, Uuid)> = rec
        .seats
        .iter()
        .enumerate()
        .filter_map(|(i, s)| s.user_id.map(|u| (i, u)))
        .collect();
    let mut deltas = vec![None; rec.seats.len()];
    if game.rated() && registered.len() >= 2 {
        let mut ratings = Vec::with_capacity(registered.len());
        for (_, user) in &registered {
            let r: Option<i32> = sqlx::query_scalar(
                "SELECT rating FROM ratings WHERE user_id = $1 AND game_slug = $2",
            )
            .bind(user)
            .bind(&rec.game_slug)
            .fetch_optional(&mut *tx)
            .await
            .map_err(db_error)?;
            ratings.push(r.unwrap_or(elo::INITIAL_RATING));
        }
        let ranks: Vec<u32> = registered.iter().map(|(i, _)| standing.ranks[*i]).collect();
        for ((i, _), d) in registered.iter().zip(elo::deltas(&ratings, &ranks)) {
            deltas[*i] = Some(d);
        }
    }

    for (i, seat) in rec.seats.iter().enumerate() {
        let winner = standing.winners.contains(&i);
        sqlx::query(
            "UPDATE match_players SET total = $3, rank = $4, is_winner = $5, rating_delta = $6 \
             WHERE match_id = $1 AND seat = $2",
        )
        .bind(rec.id)
        .bind(i as i16)
        .bind(standing.totals[i])
        .bind(standing.ranks[i] as i32)
        .bind(winner)
        .bind(deltas[i])
        .execute(&mut *tx)
        .await
        .map_err(db_error)?;
        if let Some(user) = seat.user_id {
            let delta = deltas[i].unwrap_or(0);
            for slug in [rec.game_slug.as_str(), "*"] {
                sqlx::query(
                    "INSERT INTO ratings (user_id, game_slug, rating, games_played, wins) \
                     VALUES ($1, $2, $3 + $4, 1, $5::int) \
                     ON CONFLICT (user_id, game_slug) DO UPDATE SET \
                       rating = ratings.rating + $4, \
                       games_played = ratings.games_played + 1, \
                       wins = ratings.wins + $5::int",
                )
                .bind(user)
                .bind(slug)
                .bind(elo::INITIAL_RATING)
                .bind(delta)
                .bind(winner)
                .execute(&mut *tx)
                .await
                .map_err(db_error)?;
            }
        }
    }

    sqlx::query(
        "UPDATE matches SET status = 'finished', finished_at = now(), outcome = $2 WHERE id = $1",
    )
    .bind(rec.id)
    .bind(standing.outcome)
    .execute(&mut *tx)
    .await
    .map_err(db_error)?;
    tx.commit().await.map_err(db_error)?;

    for (_, user) in registered {
        badges::award(&state.db, user).await?;
    }
    Ok(())
}
