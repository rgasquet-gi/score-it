// SPDX-License-Identifier: Apache-2.0
//! The game catalog, with search.

use crate::api::games;
use crate::components::icons::{icon, Icon};
use crate::components::{ErrorBox, Loading, RequireUser};
use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::hooks::use_query_map;

#[component]
pub fn Catalog() -> impl IntoView {
    let query_map = use_query_map();
    let initial = query_map.get_untracked().get("q").unwrap_or_default();
    let query = RwSignal::new(initial.clone());
    // Only a search submitted from the home screen is recorded as "missing",
    // not every keystroke typed here.
    let results = Resource::new(
        move || query.get(),
        move |q| {
            let record = q == initial;
            games::search_games(q, record)
        },
    );
    let toggle = Action::new(|(slug, kind): &(String, String)| {
        games::toggle_collection(slug.clone(), kind.clone())
    });
    Effect::new(move |_| {
        if toggle.value().get().is_some() {
            results.refetch();
        }
    });

    view! {
        <Title text="Jeux"/>
        <RequireUser>
            <h1>"Choisir un jeu"</h1>
            <div class="search">
                {icon(Icon::Search)}
                <label class="sr-only" for="catalog-search">"Rechercher un jeu"</label>
                <input id="catalog-search" type="search" placeholder="Chercher un jeu…" autocomplete="off"
                    prop:value=move || query.get()
                    on:input=move |ev| query.set(event_target_value(&ev))/>
            </div>
            <Transition fallback=|| view! { <Loading/> }>
                {move || results.get().map(|r| match r {
                    Err(e) => view! { <ErrorBox error=e/> }.into_any(),
                    Ok(list) if list.is_empty() => view! {
                        <p class="empty-text">
                            "Aucun jeu ne correspond. Votre recherche est transmise à l'équipe pour l'ajouter au catalogue."
                        </p>
                    }.into_any(),
                    Ok(list) => view! {
                        <ul class="list">
                            {list.into_iter().map(|g| {
                                let slug = g.slug.clone();
                                let fav = g.favorite;
                                view! {
                                    <li class="row">
                                        <a class="row-main" href=format!("/nouvelle-partie/{}", g.slug)>
                                            <strong>{g.name}</strong>
                                            <small>
                                                {g.category.unwrap_or_default()} " · "
                                                {g.min_players} "–" {g.max_players} " joueurs"
                                                {g.owned.then_some(" · dans ma ludothèque")}
                                            </small>
                                        </a>
                                        <button class="icon-btn" class:on=fav
                                            aria-label=if fav { "Retirer des favoris" } else { "Ajouter aux favoris" }
                                            aria-pressed=fav.to_string()
                                            on:click=move |_| { toggle.dispatch((slug.clone(), "favorite".into())); }>
                                            {icon(Icon::Star)}
                                        </button>
                                    </li>
                                }
                            }).collect_view()}
                        </ul>
                    }.into_any(),
                })}
            </Transition>
        </RequireUser>
    }
}
