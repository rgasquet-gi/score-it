// SPDX-License-Identifier: Apache-2.0
//! ELO rankings: friends or everyone, overall or per game.

use crate::api::{games, social};
use crate::components::{Avatar, ErrorBox, Loading, RequireUser};
use leptos::prelude::*;
use leptos_meta::Title;

#[component]
pub fn Leaderboard() -> impl IntoView {
    let friends_only = RwSignal::new(true);
    let game = RwSignal::new(None::<String>);
    let rows = Resource::new(
        move || (game.get(), friends_only.get()),
        |(g, f)| social::leaderboard(g, f),
    );
    let catalog = Resource::new(|| (), |_| games::search_games(String::new(), false));

    view! {
        <Title text="Classement"/>
        <RequireUser>
            <h1>"Classement"</h1>
            <div class="segmented" role="tablist" aria-label="Portée du classement">
                <button role="tab" aria-selected=move || friends_only.get().to_string()
                    class:on=move || friends_only.get() on:click=move |_| friends_only.set(true)>"Amis"</button>
                <button role="tab" aria-selected=move || (!friends_only.get()).to_string()
                    class:on=move || !friends_only.get() on:click=move |_| friends_only.set(false)>"Tout le monde"</button>
            </div>
            <div class="chips scroll-x" role="group" aria-label="Jeu">
                <button class="chip" class:on=move || game.get().is_none() on:click=move |_| game.set(None)>"Tous les jeux"</button>
                <Transition fallback=|| ()>
                    {move || catalog.get().and_then(|r| r.ok()).map(|list| list.into_iter().map(|g| {
                        let slug = g.slug.clone();
                        let s2 = slug.clone();
                        view! {
                            <button class="chip" class:on=move || game.get().as_deref() == Some(s2.as_str())
                                on:click=move |_| game.set(Some(slug.clone()))>{g.name}</button>
                        }
                    }).collect_view())}
                </Transition>
            </div>
            <Transition fallback=|| view! { <Loading/> }>
                {move || rows.get().map(|r| match r {
                    Err(e) => view! { <ErrorBox error=e/> }.into_any(),
                    Ok(list) if list.is_empty() => view! {
                        <p class="empty-text">"Personne n'est encore classé ici. Terminez une partie entre joueurs inscrits !"</p>
                    }.into_any(),
                    Ok(list) => view! {
                        <ol class="ranking">
                            {list.into_iter().enumerate().map(|(i, row)| {
                                let pct = if row.games_played > 0 { row.wins * 100 / row.games_played } else { 0 };
                                view! {
                                    <li class="rank-row big" class:first={row.rank == 1} class:me=row.is_me>
                                        <span class="rank">{row.rank}</span>
                                        <Avatar name=row.player.display_name.clone() seat=i/>
                                        <span class="grow">
                                            <strong>{if row.is_me { "Toi".to_string() } else { row.player.display_name.clone() }}</strong>
                                            <small>{row.games_played} " parties · " {pct} " % de victoires"</small>
                                        </span>
                                        <span class="elo"><strong>{row.player.rating}</strong><small>"ELO"</small></span>
                                    </li>
                                }
                            }).collect_view()}
                        </ol>
                    }.into_any(),
                })}
            </Transition>
        </RequireUser>
    }
}
