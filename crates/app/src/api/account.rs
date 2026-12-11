// SPDX-License-Identifier: Apache-2.0
//! Sign-up, sign-in, profile and account deletion.

use crate::model::{AppInfo, Me};
use leptos::prelude::*;
use time::Date;

#[cfg(feature = "ssr")]
use crate::backend::{auth, db_error, state, user_error};

/// Instance information: brand assets and version.
#[server(endpoint = "get_app_info")]
pub async fn get_app_info() -> Result<AppInfo, ServerFnError> {
    let state = state()?;
    Ok(AppInfo {
        branding: state.settings.branding,
        version: env!("CARGO_PKG_VERSION").to_string(),
        min_age: state.settings.legal.min_age,
    })
}

/// The signed-in user, if any.
#[server(endpoint = "get_me")]
pub async fn get_me() -> Result<Option<Me>, ServerFnError> {
    auth::current_user().await
}

#[server(endpoint = "register")]
pub async fn register(
    email: String,
    display_name: String,
    password: String,
    // Checkboxes: sent only when ticked.
    accept_terms: Option<String>,
    old_enough: Option<String>,
) -> Result<Me, ServerFnError> {
    let state = state()?;
    if accept_terms.is_none() {
        return Err(user_error(
            "Vous devez accepter les conditions d'utilisation.",
        ));
    }
    let min_age = state.settings.legal.min_age;
    if min_age > 0 && old_enough.is_none() {
        return Err(user_error(format!(
            "Vous devez avoir {min_age} ans ou plus pour créer un compte."
        )));
    }
    let email = auth::normalize_email(&email)?;
    let display_name = auth::validate_display_name(&display_name)?;
    auth::validate_password(&password)?;
    // Each attempt costs an Argon2 hash and could probe e-mail addresses:
    // a client gets the same budget as for sign-ins.
    let client = auth::client_id(&state).await;
    auth::check_rate_limit(&state, auth::REGISTER_MARKER, &client).await?;
    auth::record_failed_attempt(&state, auth::REGISTER_MARKER, &client).await?;
    let hash = auth::hash(&password).await?;
    let id = uuid::Uuid::new_v4();
    let inserted = sqlx::query(
        "INSERT INTO users (id, email, display_name, password_hash, terms_accepted_at) \
         VALUES ($1, $2, $3, $4, now()) ON CONFLICT DO NOTHING",
    )
    .bind(id)
    .bind(&email)
    .bind(&display_name)
    .bind(&hash)
    .execute(&state.db)
    .await
    .map_err(db_error)?;
    if inserted.rows_affected() == 0 {
        // Same message for a taken e-mail and a taken name: says no more than needed.
        return Err(user_error("Cette adresse ou ce pseudo est déjà utilisé."));
    }
    auth::start_session(&state, id).await?;
    Ok(Me {
        id,
        email,
        display_name,
        first_name: None,
        last_name: None,
        birth_date: None,
        avatar: "dice".into(),
        is_public: true,
        is_admin: false,
        rating: score_core::elo::INITIAL_RATING,
    })
}

#[server(endpoint = "login")]
pub async fn login(email: String, password: String) -> Result<Me, ServerFnError> {
    let state = state()?;
    let invalid = || user_error("E-mail ou mot de passe incorrect.");
    let email = auth::normalize_email(&email).map_err(|_| invalid())?;
    let client = auth::client_id(&state).await;
    auth::check_rate_limit(&state, &email, &client).await?;
    let row: Option<(uuid::Uuid, String)> =
        sqlx::query_as("SELECT id, password_hash FROM users WHERE email = $1")
            .bind(&email)
            .fetch_optional(&state.db)
            .await
            .map_err(db_error)?;
    // Same work for unknown accounts, so timing does not reveal them.
    let ok = auth::verify(&password, row.as_ref().map(|(_, h)| h.as_str())).await;
    let Some((id, _)) = row.filter(|_| ok) else {
        auth::record_failed_attempt(&state, &email, &client).await?;
        return Err(invalid());
    };
    auth::start_session(&state, id).await?;
    auth::current_user_by_id(&state, id).await
}

#[server(endpoint = "logout")]
pub async fn logout() -> Result<(), ServerFnError> {
    auth::end_session().await
}

/// Always answers the same way, whether the address exists or not.
#[server(endpoint = "request_password_reset")]
pub async fn request_password_reset(email: String) -> Result<(), ServerFnError> {
    let state = state()?;
    let Ok(email) = auth::normalize_email(&email) else {
        return Ok(());
    };
    let client = auth::client_id(&state).await;
    auth::check_rate_limit(&state, &email, &client).await?;
    // Counted like a failed sign-in so that resets cannot be used to spam.
    auth::record_failed_attempt(&state, &email, &client).await?;
    let user: Option<uuid::Uuid> = sqlx::query_scalar("SELECT id FROM users WHERE email = $1")
        .bind(&email)
        .fetch_optional(&state.db)
        .await
        .map_err(db_error)?;
    if let Some(user) = user {
        let (token, hash) = auth::new_token();
        sqlx::query(
            "INSERT INTO password_resets (token_hash, user_id, expires_at) \
             VALUES ($1, $2, now() + interval '1 hour')",
        )
        .bind(&hash)
        .bind(user)
        .execute(&state.db)
        .await
        .map_err(db_error)?;
        let link = format!("{}/reinitialiser?jeton={token}", state.settings.public_url);
        crate::backend::mail::send_reset(&state, &email, &link).await;
    }
    Ok(())
}

#[server(endpoint = "reset_password")]
pub async fn reset_password(token: String, password: String) -> Result<(), ServerFnError> {
    let state = state()?;
    auth::validate_password(&password)?;
    let hash = auth::hash(&password).await?;
    let mut tx = state.db.begin().await.map_err(db_error)?;
    let user: Option<uuid::Uuid> = sqlx::query_scalar(
        "UPDATE password_resets SET used_at = now() \
         WHERE token_hash = $1 AND used_at IS NULL AND expires_at > now() RETURNING user_id",
    )
    .bind(auth::token_hash(&token))
    .fetch_optional(&mut *tx)
    .await
    .map_err(db_error)?;
    let user = user.ok_or_else(|| user_error("Ce lien a expiré ou a déjà servi."))?;
    sqlx::query("UPDATE users SET password_hash = $2 WHERE id = $1")
        .bind(user)
        .bind(&hash)
        .execute(&mut *tx)
        .await
        .map_err(db_error)?;
    // Every existing session is closed after a password change.
    sqlx::query("DELETE FROM sessions WHERE user_id = $1")
        .bind(user)
        .execute(&mut *tx)
        .await
        .map_err(db_error)?;
    tx.commit().await.map_err(db_error)?;
    Ok(())
}

#[server(endpoint = "update_profile")]
pub async fn update_profile(
    display_name: String,
    first_name: Option<String>,
    last_name: Option<String>,
    birth_date: Option<Date>,
    avatar: String,
    is_public: bool,
) -> Result<Me, ServerFnError> {
    let state = state()?;
    let me = auth::require_user().await?;
    let display_name = auth::validate_display_name(&display_name)?;
    if !crate::model::AVATARS.contains(&avatar.as_str()) {
        return Err(user_error("Avatar inconnu."));
    }
    let clean = |s: Option<String>| {
        s.map(|s| s.trim().chars().take(64).collect::<String>())
            .filter(|s| !s.is_empty())
    };
    let result = sqlx::query(
        "UPDATE users SET display_name = $2, first_name = $3, last_name = $4, birth_date = $5, \
         avatar = $6, is_public = $7 WHERE id = $1",
    )
    .bind(me.id)
    .bind(&display_name)
    .bind(clean(first_name))
    .bind(clean(last_name))
    .bind(birth_date)
    .bind(&avatar)
    .bind(is_public)
    .execute(&state.db)
    .await;
    match result {
        Err(sqlx::Error::Database(e)) if e.is_unique_violation() => {
            return Err(user_error("Ce pseudo est déjà utilisé."))
        }
        other => other.map_err(db_error)?,
    };
    auth::current_user_by_id(&state, me.id).await
}

#[server(endpoint = "change_password")]
pub async fn change_password(current: String, new: String) -> Result<(), ServerFnError> {
    let state = state()?;
    let me = auth::require_user().await?;
    auth::validate_password(&new)?;
    let hash: String = sqlx::query_scalar("SELECT password_hash FROM users WHERE id = $1")
        .bind(me.id)
        .fetch_one(&state.db)
        .await
        .map_err(db_error)?;
    if !auth::verify(&current, Some(&hash)).await {
        return Err(user_error("Mot de passe actuel incorrect."));
    }
    let new_hash = auth::hash(&new).await?;
    sqlx::query("UPDATE users SET password_hash = $2 WHERE id = $1")
        .bind(me.id)
        .bind(new_hash)
        .execute(&state.db)
        .await
        .map_err(db_error)?;
    sqlx::query("DELETE FROM sessions WHERE user_id = $1")
        .bind(me.id)
        .execute(&state.db)
        .await
        .map_err(db_error)?;
    auth::start_session(&state, me.id).await
}

/// RGPD: deletes the account. Games stay for the other players, under
/// "Ancien joueur".
#[server(endpoint = "delete_account")]
pub async fn delete_account(password: String) -> Result<(), ServerFnError> {
    let state = state()?;
    let me = auth::require_user().await?;
    let hash: String = sqlx::query_scalar("SELECT password_hash FROM users WHERE id = $1")
        .bind(me.id)
        .fetch_one(&state.db)
        .await
        .map_err(db_error)?;
    if !auth::verify(&password, Some(&hash)).await {
        return Err(user_error("Mot de passe incorrect."));
    }
    auth::delete_user(&state.db, me.id)
        .await
        .map_err(db_error)?;
    auth::end_session().await
}

/// RGPD: everything stored about the user, as JSON.
#[server(endpoint = "export_my_data")]
pub async fn export_my_data() -> Result<String, ServerFnError> {
    let state = state()?;
    let me = auth::require_user().await?;
    let data: serde_json::Value = sqlx::query_scalar(
        "SELECT json_build_object( \
           'profile', (SELECT to_jsonb(u) - 'password_hash' FROM users u WHERE u.id = $1), \
           'ratings', (SELECT coalesce(json_agg(r), '[]') FROM ratings r WHERE r.user_id = $1), \
           'collections', (SELECT coalesce(json_agg(c), '[]') FROM collections c WHERE c.user_id = $1), \
           'badges', (SELECT coalesce(json_agg(b), '[]') FROM user_badges b WHERE b.user_id = $1), \
           'friendships', (SELECT coalesce(json_agg(f), '[]') FROM friendships f \
                            WHERE f.requester_id = $1 OR f.addressee_id = $1), \
           'matches', (SELECT coalesce(json_agg(m), '[]') FROM matches m \
                        WHERE m.owner_id = $1 OR m.id IN (SELECT match_id FROM match_players WHERE user_id = $1)) \
         )",
    )
    .bind(me.id)
    .fetch_one(&state.db)
    .await
    .map_err(db_error)?;
    Ok(serde_json::to_string_pretty(&data).unwrap_or_default())
}
