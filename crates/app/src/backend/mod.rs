// SPDX-License-Identifier: Apache-2.0
//! Server-only code: shared state, authentication, database access.

pub mod auth;
pub mod badges;
pub mod legal;
pub mod mail;
pub mod matches;

use leptos::prelude::*;
use score_core::Catalog;
use sqlx::PgPool;
use std::sync::{Arc, RwLock};

/// Settings that change how the server behaves.
#[derive(Debug, Clone)]
pub struct Settings {
    /// Send cookies with the `Secure` flag (true behind HTTPS).
    pub secure_cookies: bool,
    /// Brand assets are available under `/branding`.
    pub branding: bool,
    /// Public address, used in password reset links.
    pub public_url: String,
    /// Honour `X-Forwarded-For` to identify clients (only behind a trusted proxy).
    pub trust_proxy: bool,
    /// Outgoing mail; `None` logs password reset links instead.
    pub smtp: Option<SmtpSettings>,
    /// Publisher, host and privacy settings for the legal pages.
    pub legal: crate::model::Legal,
    /// Folder of Markdown files replacing the built-in legal texts.
    pub legal_dir: std::path::PathBuf,
}

#[derive(Debug, Clone)]
pub struct SmtpSettings {
    pub url: String,
    pub from: String,
}

/// State shared by every request.
#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub catalog: Arc<RwLock<Catalog>>,
    pub catalog_errors: Arc<RwLock<Vec<String>>>,
    pub settings: Arc<Settings>,
}

impl AppState {
    pub fn catalog(&self) -> std::sync::RwLockReadGuard<'_, Catalog> {
        self.catalog.read().unwrap_or_else(|e| e.into_inner())
    }
}

/// The state, from inside a server function.
pub fn state() -> Result<AppState, ServerFnError> {
    use_context::<AppState>().ok_or_else(|| ServerFnError::new("server state unavailable"))
}

/// An error shown to the user as is.
pub fn user_error(message: impl Into<String>) -> ServerFnError {
    ServerFnError::ServerError(message.into())
}

/// Logs a database error and returns a generic message: internal details
/// never reach the browser.
pub fn db_error(e: sqlx::Error) -> ServerFnError {
    tracing::error!(error = %e, "database error");
    ServerFnError::ServerError("Erreur du serveur, réessayez plus tard.".into())
}
