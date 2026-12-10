// SPDX-License-Identifier: Apache-2.0
//! Administration dashboard.

use crate::api::admin;
use crate::components::{ErrorBox, Loading, RequireUser};
use leptos::prelude::*;
use leptos_meta::Title;

#[component]
pub fn Admin() -> impl IntoView {
    let stats = Resource::new(|| (), |_| admin::get_admin_stats());
    view! {
        <Title text="Administration"/>
        <RequireUser>
            <h1>"Administration"</h1>
            <Transition fallback=|| view! { <Loading/> }>
                {move || stats.get().map(|r| match r {
                    Err(e) => view! { <ErrorBox error=e/> }.into_any(),
                    Ok(s) => view! {
                        <div class="recap-grid">
                            <div class="stat stat-coral"><strong>{s.users}</strong><span>"joueurs"</span></div>
                            <div class="stat"><strong>{s.users_last_30_days}</strong><span>"nouveaux (30 j)"</span></div>
                            <div class="stat stat-honey"><strong>{s.matches}</strong><span>"parties terminées"</span></div>
                            <div class="stat"><strong>{s.matches_last_30_days}</strong><span>"parties (30 j)"</span></div>
                        </div>
                        <h2>"Jeux les plus joués"</h2>
                        <ol class="ranking">
                            {s.top_games.into_iter().map(|(g, n)| view! {
                                <li class="rank-row"><span class="grow">{g}</span><strong>{n}</strong></li>
                            }).collect_view()}
                        </ol>
                        <h2>"Jeux recherchés mais absents"</h2>
                        {if s.missing_games.is_empty() {
                            view! { <p class="empty-text">"Aucune recherche infructueuse."</p> }.into_any()
                        } else {
                            view! {
                                <ol class="ranking">
                                    {s.missing_games.into_iter().map(|(q, n)| view! {
                                        <li class="rank-row"><span class="grow">{q}</span><strong>{n}</strong></li>
                                    }).collect_view()}
                                </ol>
                            }.into_any()
                        }}
                        <h2>"Fichiers de jeu invalides"</h2>
                        {if s.catalog_errors.is_empty() {
                            view! { <p class="empty-text">"Tous les fichiers de jeu sont valides."</p> }.into_any()
                        } else {
                            view! { <ul class="errors">{s.catalog_errors.into_iter().map(|e| view! { <li><code>{e}</code></li> }).collect_view()}</ul> }.into_any()
                        }}
                    }.into_any(),
                })}
            </Transition>
        </RequireUser>
    }
}
