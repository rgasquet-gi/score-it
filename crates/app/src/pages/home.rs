// SPDX-License-Identifier: Apache-2.0
//! "Jouer": the home screen.

use crate::api::{games, matches};
use crate::components::icons::{icon, Icon};
use crate::components::{GameTile, Loading, RequireUser};
use crate::model::MatchStatus;
use crate::use_session;
use leptos::prelude::*;
use leptos_meta::Title;

#[component]
pub fn Home() -> impl IntoView {
    let session = use_session();
    view! {
        <Title text=""/>
        <Transition fallback=|| view! { <Loading/> }>
            {move || match session.me.get() {
                Some(Ok(Some(_))) => view! { <Dashboard/> }.into_any(),
                Some(_) => view! { <Welcome/> }.into_any(),
                None => view! { <Loading/> }.into_any(),
            }}
        </Transition>
    }
}

/// Landing page for visitors.
#[component]
fn Welcome() -> impl IntoView {
    view! {
        <section class="hero">
            <h1>"Comptez les points,"<br/>"jouez plus."</h1>
            <p>"Score It tient la feuille de score de vos jeux de société : Skyjo, Tarot, Skull King et 22 autres, avec leurs vraies règles."</p>
            <a class="btn btn-primary btn-block" href="/inscription">"Créer un compte"</a>
            <a class="btn btn-ghost btn-block" href="/connexion">"J'ai déjà un compte"</a>
        </section>
    }
}

#[component]
fn Dashboard() -> impl IntoView {
    let session = use_session();
    let name = move || session.user().map(|m| m.display_name).unwrap_or_default();
    let current = Resource::new(|| (), |_| matches::history(None, None, None, None, 0));
    let favorites = Resource::new(|| (), |_| games::my_games("favorite".into()));
    let all = Resource::new(|| (), |_| games::search_games(String::new(), false));

    view! {
        <RequireUser>
            <section class="hello">
                <p class="hello-name">"Salut " {name}</p>
                <h1>"On joue à quoi ce soir ?"</h1>
            </section>

            <form class="search" action="/jeux" method="get" role="search">
                {icon(Icon::Search)}
                <label class="sr-only" for="home-search">"Rechercher un jeu"</label>
                <input id="home-search" type="search" name="q" placeholder="Chercher un jeu…" autocomplete="off"/>
            </form>

            <Transition fallback=|| ()>
                {move || {
                    current.get().and_then(|r| r.ok()).and_then(|list| {
                        list.into_iter().find(|m| m.status == MatchStatus::Playing).map(|m| {
                            view! {
                                <a class="resume" href=format!("/partie/{}", m.id)>
                                    <span class="resume-icon">{icon(Icon::Dice)}</span>
                                    <span class="resume-text">
                                        <span class="overline">"Partie en cours"</span>
                                        <strong>{m.game_name}</strong>
                                        <span>{m.players.join(", ")}</span>
                                    </span>
                                    {icon(Icon::Chevron)}
                                </a>
                            }
                        })
                    })
                }}
            </Transition>

            <div class="section-head">
                <h2>"Tes jeux"</h2>
                <a href="/jeux">"Tout voir"</a>
            </div>
            <Transition fallback=|| view! { <Loading/> }>
                {move || {
                    let favs = favorites.get().and_then(|r| r.ok()).unwrap_or_default();
                    let cards = if favs.is_empty() {
                        all.get().and_then(|r| r.ok()).unwrap_or_default().into_iter().take(5).collect()
                    } else {
                        favs.into_iter().take(5).collect::<Vec<_>>()
                    };
                    view! {
                        <div class="tiles">
                            {cards.into_iter().enumerate().map(|(i, g)| view! { <GameTile game=g index=i/> }).collect_view()}
                            <a class="tile tile-add" href="/jeux">
                                {icon(Icon::Plus)}
                                <span>"Tous les jeux"</span>
                            </a>
                        </div>
                    }
                }}
            </Transition>

            <a class="btn btn-ink btn-block cta" href="/jeux">
                {icon(Icon::Plus)} "Nouvelle partie"
            </a>
            <p class="links-row">
                <a href="/historique">"Historique des parties"</a>
            </p>
        </RequireUser>
    }
}
