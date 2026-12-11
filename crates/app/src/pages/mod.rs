// SPDX-License-Identifier: Apache-2.0
//! One module per screen.

pub mod admin;
pub mod auth;
pub mod friends;
pub mod games;
pub mod history;
pub mod home;
pub mod leaderboard;
pub mod legal;
pub mod new_match;
pub mod play;
pub mod profile;
pub mod recap;

use leptos::prelude::*;

#[component]
pub fn NotFound() -> impl IntoView {
    #[cfg(feature = "ssr")]
    if let Some(resp) = use_context::<leptos_axum::ResponseOptions>() {
        resp.set_status(axum::http::StatusCode::NOT_FOUND);
    }
    view! {
        <section class="empty">
            <h1>"Page introuvable"</h1>
            <a class="btn btn-primary" href="/">"Retour à l'accueil"</a>
        </section>
    }
}
