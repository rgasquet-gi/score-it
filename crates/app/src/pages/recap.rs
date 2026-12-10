// SPDX-License-Identifier: Apache-2.0
//! The year in review.

use crate::api::social;
use crate::components::icons::{icon, Icon};
use crate::components::{ErrorBox, Loading, RequireUser};
use crate::share;
use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::hooks::use_params_map;

#[component]
pub fn RecapPage() -> impl IntoView {
    let params = use_params_map();
    let year = move || {
        params
            .read()
            .get("year")
            .and_then(|y| y.parse::<i32>().ok())
            .unwrap_or(2026)
    };
    let recap = Resource::new(year, social::yearly_recap);
    view! {
        <Title text="Récap"/>
        <RequireUser>
            <Transition fallback=|| view! { <Loading/> }>
                {move || recap.get().map(|r| match r {
                    Err(e) => view! { <ErrorBox error=e/> }.into_any(),
                    Ok(r) => {
                        let text = format!(
                            "Mon année {} sur Score It : {} parties, {} victoires, {} jeux différents{}",
                            r.year, r.games_played, r.wins, r.distinct_games,
                            r.favourite_game.as_ref().map(|g| format!(", surtout {g}")).unwrap_or_default()
                        );
                        view! {
                            <section class="recap">
                                <p class="overline">"Votre année"</p>
                                <h1 class="recap-year">{r.year}</h1>
                                <div class="recap-grid">
                                    <div class="stat stat-coral"><strong>{r.games_played}</strong><span>"parties"</span></div>
                                    <div class="stat stat-honey"><strong>{r.wins}</strong><span>"victoires"</span></div>
                                    <div class="stat"><strong>{r.distinct_games}</strong><span>"jeux différents"</span></div>
                                    <div class="stat"><strong>{r.best_streak}</strong><span>"victoires d'affilée au mieux"</span></div>
                                </div>
                                {r.favourite_game.clone().map(|g| view! { <p class="recap-line">"Votre jeu de l'année : " <strong>{g}</strong></p> })}
                                {r.top_partner.clone().map(|p| view! { <p class="recap-line">"Partenaire favori : " <strong>{p}</strong></p> })}
                                <p class="recap-line">"Classement : "
                                    <strong>{if r.rating_change >= 0 { format!("+{}", r.rating_change) } else { format!("−{}", -r.rating_change) }}</strong>
                                    " points ELO"</p>
                                <div class="actions-row">
                                    <a class="btn btn-ghost" href=format!("/recap/{}", r.year - 1)>{r.year - 1}</a>
                                    <button class="btn btn-ink grow" on:click=move |_| share(text.clone())>
                                        {icon(Icon::Share)} "Partager mon récap"
                                    </button>
                                </div>
                            </section>
                        }.into_any()
                    }
                })}
            </Transition>
        </RequireUser>
    }
}
