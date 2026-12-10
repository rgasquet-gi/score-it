// SPDX-License-Identifier: Apache-2.0
//! Badges: rewards earned by playing.

use super::db_error;
use crate::model::BadgeView;
use leptos::prelude::ServerFnError;
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, Clone, Copy)]
enum Metric {
    MatchesPlayed,
    DistinctGames,
    Wins,
    DistinctPartners,
}

struct Badge {
    id: &'static str,
    label: &'static str,
    description: &'static str,
    metric: Metric,
    goal: i64,
}

const BADGES: &[Badge] = &[
    Badge {
        id: "first-game",
        label: "Première partie",
        description: "Terminer une partie",
        metric: Metric::MatchesPlayed,
        goal: 1,
    },
    Badge {
        id: "first-win",
        label: "Premier sang",
        description: "Gagner une partie",
        metric: Metric::Wins,
        goal: 1,
    },
    Badge {
        id: "explorer",
        label: "Touche-à-tout",
        description: "Jouer à 5 jeux différents",
        metric: Metric::DistinctGames,
        goal: 5,
    },
    Badge {
        id: "collector",
        label: "Ludothécaire",
        description: "Jouer à 15 jeux différents",
        metric: Metric::DistinctGames,
        goal: 15,
    },
    Badge {
        id: "regular",
        label: "Habitué",
        description: "Terminer 100 parties",
        metric: Metric::MatchesPlayed,
        goal: 100,
    },
    Badge {
        id: "champion",
        label: "Champion",
        description: "Gagner 25 parties",
        metric: Metric::Wins,
        goal: 25,
    },
    Badge {
        id: "social",
        label: "Sociable",
        description: "Jouer avec 10 joueurs inscrits différents",
        metric: Metric::DistinctPartners,
        goal: 10,
    },
];

#[derive(sqlx::FromRow)]
struct Counts {
    matches_played: i64,
    distinct_games: i64,
    wins: i64,
    partners: i64,
}

async fn counts(db: &PgPool, user: Uuid) -> Result<Counts, ServerFnError> {
    sqlx::query_as(
        "SELECT \
           count(*) AS matches_played, \
           count(DISTINCT m.game_slug) AS distinct_games, \
           count(*) FILTER (WHERE mp.is_winner) AS wins, \
           (SELECT count(DISTINCT o.user_id) FROM match_players me \
              JOIN matches mm ON mm.id = me.match_id AND mm.status = 'finished' \
              JOIN match_players o ON o.match_id = me.match_id AND o.user_id IS NOT NULL AND o.user_id <> $1 \
              WHERE me.user_id = $1) AS partners \
         FROM match_players mp JOIN matches m ON m.id = mp.match_id \
         WHERE mp.user_id = $1 AND m.status = 'finished'",
    )
    .bind(user)
    .fetch_one(db)
    .await
    .map_err(db_error)
}

fn value(c: &Counts, m: Metric) -> i64 {
    match m {
        Metric::MatchesPlayed => c.matches_played,
        Metric::DistinctGames => c.distinct_games,
        Metric::Wins => c.wins,
        Metric::DistinctPartners => c.partners,
    }
}

/// Grants every badge the user now qualifies for.
pub async fn award(db: &PgPool, user: Uuid) -> Result<(), ServerFnError> {
    let c = counts(db, user).await?;
    for b in BADGES.iter().filter(|b| value(&c, b.metric) >= b.goal) {
        sqlx::query(
            "INSERT INTO user_badges (user_id, badge) VALUES ($1, $2) ON CONFLICT DO NOTHING",
        )
        .bind(user)
        .bind(b.id)
        .execute(db)
        .await
        .map_err(db_error)?;
    }
    Ok(())
}

/// All badges with the user's progress.
pub async fn list(db: &PgPool, user: Uuid) -> Result<Vec<BadgeView>, ServerFnError> {
    let c = counts(db, user).await?;
    let earned: Vec<String> =
        sqlx::query_scalar("SELECT badge FROM user_badges WHERE user_id = $1")
            .bind(user)
            .fetch_all(db)
            .await
            .map_err(db_error)?;
    Ok(BADGES
        .iter()
        .map(|b| BadgeView {
            id: b.id.into(),
            label: b.label.into(),
            description: b.description.into(),
            earned: earned.iter().any(|e| e == b.id),
            progress: (value(&c, b.metric).min(b.goal), b.goal),
        })
        .collect())
}
