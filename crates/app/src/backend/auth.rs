// SPDX-License-Identifier: Apache-2.0
//! Passwords, sessions and the current user.
//!
//! Sessions are random 256-bit tokens kept in an `HttpOnly` cookie; the
//! database only stores their SHA-256, so a leaked dump cannot be replayed.

use super::{db_error, state, user_error, AppState};
use crate::model::Me;
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use axum::http::{header, HeaderMap, HeaderValue};
use base64::Engine;
use leptos::prelude::*;
use leptos_axum::ResponseOptions;
use rand::Rng;
use sha2::{Digest, Sha256};
use uuid::Uuid;

pub const SESSION_COOKIE: &str = "score_it_session";
pub const SESSION_DAYS: i64 = 30;
/// Failed sign-ins allowed in 15 minutes, per (address, client) pair and per
/// client. Counting per pair rather than per address means an attacker cannot
/// lock a victim out of their own account from another network.
pub const MAX_ATTEMPTS_PER_EMAIL: i64 = 8;
pub const MAX_ATTEMPTS_PER_CLIENT: i64 = 30;
/// Pseudo e-mail under which registrations are counted (not a valid address).
pub const REGISTER_MARKER: &str = "#register";

pub fn hash_password(password: &str) -> Result<String, ServerFnError> {
    let salt = SaltString::generate(&mut argon2::password_hash::rand_core::OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|_| ServerFnError::new("hashing failed"))
}

pub fn verify_password(password: &str, hash: &str) -> bool {
    PasswordHash::new(hash)
        .map(|parsed| {
            Argon2::default()
                .verify_password(password.as_bytes(), &parsed)
                .is_ok()
        })
        .unwrap_or(false)
}

/// [`hash_password`] off the async runtime: Argon2 takes tens of
/// milliseconds of CPU and would otherwise stall other requests.
pub async fn hash(password: &str) -> Result<String, ServerFnError> {
    let password = password.to_owned();
    tokio::task::spawn_blocking(move || hash_password(&password))
        .await
        .map_err(|_| ServerFnError::new("hashing failed"))?
}

/// [`verify_password`] off the async runtime. Without a stored hash (unknown
/// account), checks against [`dummy_hash`] so both cases cost the same.
pub async fn verify(password: &str, stored: Option<&str>) -> bool {
    let password = password.to_owned();
    let stored = stored.map(str::to_owned);
    tokio::task::spawn_blocking(move || match stored {
        Some(h) => verify_password(&password, &h),
        None => {
            let _ = verify_password(&password, dummy_hash());
            false
        }
    })
    .await
    .unwrap_or(false)
}

/// A hash computed once, verified when the e-mail is unknown so that both
/// paths take the same time (no account enumeration by timing).
pub fn dummy_hash() -> &'static str {
    use std::sync::OnceLock;
    static HASH: OnceLock<String> = OnceLock::new();
    HASH.get_or_init(|| hash_password("not a real password").unwrap_or_default())
}

/// A new random token and the hash to store.
pub fn new_token() -> (String, Vec<u8>) {
    let mut bytes = [0u8; 32];
    rand::rng().fill_bytes(&mut bytes);
    let token = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes);
    let hash = token_hash(&token);
    (token, hash)
}

pub fn token_hash(token: &str) -> Vec<u8> {
    Sha256::digest(token.as_bytes()).to_vec()
}

pub fn validate_password(password: &str) -> Result<(), ServerFnError> {
    let len = password.chars().count();
    if len < 10 {
        return Err(user_error(
            "Le mot de passe doit faire au moins 10 caractères.",
        ));
    }
    if len > 128 {
        return Err(user_error(
            "Le mot de passe doit faire au plus 128 caractères.",
        ));
    }
    Ok(())
}

pub fn normalize_email(email: &str) -> Result<String, ServerFnError> {
    let email = email.trim().to_lowercase();
    let valid = email.len() <= 254
        && email.split_once('@').is_some_and(|(local, domain)| {
            !local.is_empty()
                && domain.contains('.')
                && !domain.starts_with('.')
                && !domain.ends_with('.')
        })
        && !email.chars().any(char::is_whitespace);
    if !valid {
        return Err(user_error("Adresse e-mail invalide."));
    }
    Ok(email)
}

pub fn validate_display_name(name: &str) -> Result<String, ServerFnError> {
    let name = name.trim().to_string();
    let len = name.chars().count();
    if !(2..=32).contains(&len) {
        return Err(user_error("Le pseudo doit faire entre 2 et 32 caractères."));
    }
    if !name
        .chars()
        .all(|c| c.is_alphanumeric() || " _-.'".contains(c))
    {
        return Err(user_error(
            "Le pseudo ne peut contenir que des lettres, chiffres, espaces et _ - . '",
        ));
    }
    Ok(name)
}

fn cookie_value(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(k, _)| *k == name)
        .map(|(_, v)| v.to_string())
}

fn set_cookie(value: &str, max_age: i64) {
    let Ok(state) = state() else { return };
    let secure = if state.settings.secure_cookies {
        "; Secure"
    } else {
        ""
    };
    let cookie = format!(
        "{SESSION_COOKIE}={value}; Path=/; HttpOnly; SameSite=Lax; Max-Age={max_age}{secure}"
    );
    if let (Some(resp), Ok(v)) = (
        use_context::<ResponseOptions>(),
        HeaderValue::from_str(&cookie),
    ) {
        resp.append_header(header::SET_COOKIE, v);
    }
}

/// Opens a session for `user_id` and sets the cookie.
pub async fn start_session(state: &AppState, user_id: Uuid) -> Result<(), ServerFnError> {
    let (token, hash) = new_token();
    sqlx::query(
        "INSERT INTO sessions (token_hash, user_id, expires_at) \
         VALUES ($1, $2, now() + make_interval(days => $3))",
    )
    .bind(&hash)
    .bind(user_id)
    .bind(SESSION_DAYS as i32)
    .execute(&state.db)
    .await
    .map_err(db_error)?;
    set_cookie(&token, SESSION_DAYS * 24 * 3600);
    touch(state, user_id, true).await;
    Ok(())
}

/// Records activity, which postpones the deletion of inactive accounts.
/// Writes at most once a day unless `force`.
async fn touch(state: &AppState, user_id: Uuid, force: bool) {
    let result = sqlx::query(
        "UPDATE users SET last_seen_at = now(), inactivity_warned_at = NULL          WHERE id = $1 AND ($2 OR last_seen_at < now() - interval '1 day'                             OR inactivity_warned_at IS NOT NULL)",
    )
    .bind(user_id)
    .bind(force)
    .execute(&state.db)
    .await;
    if let Err(e) = result {
        tracing::warn!(error = %e, "cannot record activity");
    }
}

/// Ends the current session, if any.
pub async fn end_session() -> Result<(), ServerFnError> {
    let state = state()?;
    if let Some(token) = session_token().await {
        sqlx::query("DELETE FROM sessions WHERE token_hash = $1")
            .bind(token_hash(&token))
            .execute(&state.db)
            .await
            .map_err(db_error)?;
    }
    set_cookie("", 0);
    Ok(())
}

async fn request_headers() -> Option<HeaderMap> {
    leptos_axum::extract::<HeaderMap>().await.ok()
}

async fn session_token() -> Option<String> {
    request_headers()
        .await
        .and_then(|h| cookie_value(&h, SESSION_COOKIE))
}

/// Identifies the client for rate limiting.
pub async fn client_id(state: &AppState) -> String {
    let headers = request_headers().await.unwrap_or_default();
    if state.settings.trust_proxy {
        if let Some(ip) = headers
            .get("x-forwarded-for")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.split(',').next())
        {
            return ip.trim().to_string();
        }
    }
    // Without a trusted proxy, use the TCP peer address.
    leptos_axum::extract::<axum::extract::ConnectInfo<std::net::SocketAddr>>()
        .await
        .map(|info| info.0.ip().to_string())
        .unwrap_or_else(|_| "unknown".into())
}

#[derive(sqlx::FromRow)]
struct MeRow {
    id: Uuid,
    email: String,
    display_name: String,
    first_name: Option<String>,
    last_name: Option<String>,
    birth_date: Option<time::Date>,
    avatar: String,
    is_public: bool,
    is_admin: bool,
    rating: Option<i32>,
}

const ME_SELECT: &str =
    "SELECT u.id, u.email, u.display_name, u.first_name, u.last_name, u.birth_date, \
       u.avatar, u.is_public, u.is_admin, r.rating \
FROM users u LEFT JOIN ratings r ON r.user_id = u.id AND r.game_slug = '*' ";

impl From<MeRow> for Me {
    fn from(r: MeRow) -> Self {
        Me {
            id: r.id,
            email: r.email,
            display_name: r.display_name,
            first_name: r.first_name,
            last_name: r.last_name,
            birth_date: r.birth_date,
            avatar: r.avatar,
            is_public: r.is_public,
            is_admin: r.is_admin,
            rating: r.rating.unwrap_or(score_core::elo::INITIAL_RATING),
        }
    }
}

/// The signed-in user, or `None`.
pub async fn current_user() -> Result<Option<Me>, ServerFnError> {
    let Some(token) = session_token().await else {
        return Ok(None);
    };
    let state = state()?;
    let row: Option<MeRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{ME_SELECT} WHERE u.id = (SELECT user_id FROM sessions \
         WHERE token_hash = $1 AND expires_at > now())"
    )))
    .bind(token_hash(&token))
    .fetch_optional(&state.db)
    .await
    .map_err(db_error)?;
    let me = row.map(Me::from);
    if let Some(me) = &me {
        touch(&state, me.id, false).await;
    }
    Ok(me)
}

/// A user by id (after sign-in, when the cookie is not sent back yet).
pub async fn current_user_by_id(state: &AppState, id: Uuid) -> Result<Me, ServerFnError> {
    let row: MeRow = sqlx::query_as(sqlx::AssertSqlSafe(format!("{ME_SELECT} WHERE u.id = $1")))
        .bind(id)
        .fetch_one(&state.db)
        .await
        .map_err(db_error)?;
    Ok(row.into())
}

/// The signed-in user, or an error asking to sign in.
pub async fn require_user() -> Result<Me, ServerFnError> {
    current_user()
        .await?
        .ok_or_else(|| user_error("Connectez-vous pour continuer."))
}

pub async fn require_admin() -> Result<Me, ServerFnError> {
    let me = require_user().await?;
    if !me.is_admin {
        return Err(user_error("Accès réservé aux administrateurs."));
    }
    Ok(me)
}

/// Deletes an account (GDPR erasure). Shared games stay for the other
/// players: the user's seats become "Ancien joueur", and a game they
/// organised passes to another registered player (or goes if there is none).
pub async fn delete_user(db: &sqlx::PgPool, id: Uuid) -> Result<(), sqlx::Error> {
    let mut tx = db.begin().await?;
    sqlx::query(
        "UPDATE matches m SET owner_id = ( \
           SELECT p.user_id FROM match_players p \
           WHERE p.match_id = m.id AND p.user_id IS NOT NULL AND p.user_id <> $1 \
           ORDER BY p.seat LIMIT 1) \
         WHERE m.owner_id = $1 AND EXISTS ( \
           SELECT 1 FROM match_players p \
           WHERE p.match_id = m.id AND p.user_id IS NOT NULL AND p.user_id <> $1)",
    )
    .bind(id)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "UPDATE match_players SET user_id = NULL, guest_name = 'Ancien joueur' WHERE user_id = $1",
    )
    .bind(id)
    .execute(&mut *tx)
    .await?;
    sqlx::query("DELETE FROM users WHERE id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await
}

/// Rejects the request when too many sign-ins failed recently.
pub async fn check_rate_limit(
    state: &AppState,
    email: &str,
    client: &str,
) -> Result<(), ServerFnError> {
    let (by_email, by_client): (i64, i64) = sqlx::query_as(
        "SELECT \
           (SELECT count(*) FROM login_attempts WHERE email = $1 AND client = $2 AND at > now() - interval '15 minutes'), \
           (SELECT count(*) FROM login_attempts WHERE client = $2 AND at > now() - interval '15 minutes')",
    )
    .bind(email)
    .bind(client)
    .fetch_one(&state.db)
    .await
    .map_err(db_error)?;
    if by_email >= MAX_ATTEMPTS_PER_EMAIL || by_client >= MAX_ATTEMPTS_PER_CLIENT {
        return Err(user_error(
            "Trop de tentatives. Réessayez dans quelques minutes.",
        ));
    }
    Ok(())
}

pub async fn record_failed_attempt(
    state: &AppState,
    email: &str,
    client: &str,
) -> Result<(), ServerFnError> {
    sqlx::query("INSERT INTO login_attempts (email, client) VALUES ($1, $2)")
        .bind(email)
        .bind(client)
        .execute(&state.db)
        .await
        .map_err(db_error)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passwords_round_trip() {
        let h = hash_password("correct horse battery").unwrap();
        assert!(verify_password("correct horse battery", &h));
        assert!(!verify_password("wrong", &h));
        assert!(!verify_password("x", "not a hash"));
    }

    #[test]
    fn tokens_are_unique_and_hashed() {
        let (a, ha) = new_token();
        let (b, _) = new_token();
        assert_ne!(a, b);
        assert_eq!(a.len(), 43);
        assert_eq!(ha, token_hash(&a));
    }

    #[test]
    fn email_and_name_validation() {
        assert_eq!(
            normalize_email(" Lea@Example.org ").unwrap(),
            "lea@example.org"
        );
        assert!(normalize_email("nope").is_err());
        assert!(normalize_email("a@b").is_err());
        assert!(normalize_email("a b@c.fr").is_err());
        assert_eq!(validate_display_name(" Léa ").unwrap(), "Léa");
        assert!(validate_display_name("<script>").is_err());
        assert!(validate_display_name("x").is_err());
        assert!(validate_password("short").is_err());
        assert!(validate_password("long enough pass").is_ok());
    }

    #[test]
    fn reads_the_session_cookie() {
        let mut h = HeaderMap::new();
        h.insert(
            header::COOKIE,
            HeaderValue::from_static("a=1; score_it_session=tok; b=2"),
        );
        assert_eq!(cookie_value(&h, SESSION_COOKIE).as_deref(), Some("tok"));
        assert_eq!(cookie_value(&h, "missing"), None);
    }
}
