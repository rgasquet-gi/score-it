// SPDX-License-Identifier: Apache-2.0
//! Building blocks shared by the pages.

pub mod icons;

use crate::{error_text, use_session};
use leptos::prelude::*;
use leptos_router::hooks::use_location;

/// Logo, or a text wordmark when the brand assets are not installed.
#[component]
pub fn Wordmark() -> impl IntoView {
    let session = use_session();
    view! {
        <Transition fallback=|| view! { <span class="wordmark">"Score it"</span> }>
            {move || {
                let branding = session.info.get().and_then(|r| r.ok()).is_some_and(|i| i.branding);
                if branding {
                    view! { <img class="logo" src="/branding/logo.png" alt="Score it"/> }.into_any()
                } else {
                    view! { <span class="wordmark">"Score it"</span> }.into_any()
                }
            }}
        </Transition>
    }
}

#[component]
pub fn Header() -> impl IntoView {
    let session = use_session();
    view! {
        <header class="topbar">
            <a href="/" class="topbar-home" aria-label="Accueil">
                <Wordmark/>
            </a>
            <Transition fallback=|| ()>
                {move || {
                    session.user().map(|me| {
                        view! {
                            <a href="/profil" class="avatar avatar-sm" aria-label="Mon profil">
                                {initials(&me.display_name)}
                            </a>
                        }
                    })
                }}
            </Transition>
        </header>
    }
}

/// Bottom navigation, in thumb reach. Hidden for signed-out visitors.
#[component]
pub fn BottomNav() -> impl IntoView {
    let session = use_session();
    let location = use_location();
    let current = move |prefix: &'static str| {
        let path = location.pathname.get();
        if prefix == "/" {
            path == "/"
                || path.starts_with("/partie")
                || path.starts_with("/nouvelle-partie")
                || path.starts_with("/jeux")
        } else {
            path.starts_with(prefix)
        }
    };
    let item = move |href: &'static str, label: &'static str, icon: icons::Icon| {
        view! {
            <a href=href class="nav-item" class:active=move || current(href)
                aria-current=move || current(href).then_some("page")>
                {icons::icon(icon)}
                <span>{label}</span>
            </a>
        }
    };
    view! {
        <Transition fallback=|| ()>
            {move || {
                session.user().map(|_| {
                    view! {
                        <nav class="bottom-nav" aria-label="Navigation principale">
                            {item("/", "Jouer", icons::Icon::Dice)}
                            {item("/classement", "Classement", icons::Icon::Trophy)}
                            {item("/amis", "Amis", icons::Icon::Friends)}
                            {item("/profil", "Profil", icons::Icon::User)}
                        </nav>
                    }
                })
            }}
        </Transition>
    }
}

/// Two-letter initials for an avatar.
pub fn initials(name: &str) -> String {
    let mut words = name.split_whitespace();
    match (words.next(), words.next()) {
        (Some(a), Some(b)) => a
            .chars()
            .take(1)
            .chain(b.chars().take(1))
            .collect::<String>()
            .to_uppercase(),
        (Some(a), None) => a.chars().take(2).collect::<String>().to_uppercase(),
        _ => "?".into(),
    }
}

/// Colour of a seat, from the brand palette.
pub fn seat_class(seat: usize) -> &'static str {
    ["seat-0", "seat-1", "seat-2", "seat-3", "seat-4", "seat-5"][seat % 6]
}

#[component]
pub fn Avatar(
    #[prop(into)] name: String,
    #[prop(default = 0)] seat: usize,
    #[prop(optional)] small: bool,
) -> impl IntoView {
    view! {
        <span class=format!("avatar {} {}", seat_class(seat), if small { "avatar-sm" } else { "" }) aria-hidden="true">
            {initials(&name)}
        </span>
    }
}

/// A game in a grid of tiles; links to starting a game.
#[component]
pub fn GameTile(game: crate::model::GameCard, #[prop(default = 0)] index: usize) -> impl IntoView {
    let rule = if game.cooperative {
        "Coopératif"
    } else if game.lowest_wins {
        "Le plus bas gagne"
    } else {
        "Le plus haut gagne"
    };
    view! {
        <a class=format!("tile tile-{}", index % 4) href=format!("/nouvelle-partie/{}", game.slug)>
            <span class="tile-icon">{icons::icon(if game.favorite { icons::Icon::Star } else { icons::Icon::Dice })}</span>
            <span class="tile-name">{game.name}</span>
            <span class="tile-rule">{rule}</span>
        </a>
    }
}

/// Shows an error coming from the server.
#[component]
pub fn ErrorBox(error: ServerFnError) -> impl IntoView {
    view! { <p class="error" role="alert">{error_text(&error)}</p> }
}

#[component]
pub fn Loading() -> impl IntoView {
    view! { <p class="loading" aria-live="polite">"Chargement…"</p> }
}

/// Shown on pages that need an account.
#[component]
pub fn SignInPrompt() -> impl IntoView {
    view! {
        <section class="empty">
            <h1>"Connectez-vous"</h1>
            <p>"Cette page est réservée aux joueurs inscrits."</p>
            <a class="btn btn-primary" href="/connexion">"Se connecter"</a>
            <a class="btn btn-ghost" href="/inscription">"Créer un compte"</a>
        </section>
    }
}

/// Renders `children` when signed in, a sign-in prompt otherwise.
#[component]
pub fn RequireUser(children: ChildrenFn) -> impl IntoView {
    let session = use_session();
    let children = StoredValue::new(children);
    view! {
        <Transition fallback=|| view! { <Loading/> }>
            {move || match session.me.get() {
                None => view! { <Loading/> }.into_any(),
                Some(Ok(Some(_))) => children.read_value()().into_any(),
                Some(Ok(None)) => view! { <SignInPrompt/> }.into_any(),
                Some(Err(e)) => view! { <ErrorBox error=e/> }.into_any(),
            }}
        </Transition>
    }
}
