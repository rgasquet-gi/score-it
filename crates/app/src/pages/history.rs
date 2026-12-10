// SPDX-License-Identifier: Apache-2.0
//! Game history with filters.

use crate::api::{games, matches};
use crate::components::icons::{icon, Icon};
use crate::components::{ErrorBox, Loading, RequireUser};
use crate::model::{format_date, parse_date, MatchStatus};
use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::hooks::use_query_map;
use uuid::Uuid;

#[component]
pub fn History() -> impl IntoView {
    let query = use_query_map();
    let with = move || {
        query
            .read()
            .get("avec")
            .and_then(|s| s.parse::<Uuid>().ok())
    };
    let game = RwSignal::new(None::<String>);
    let from = RwSignal::new(String::new());
    let to = RwSignal::new(String::new());
    let page = RwSignal::new(0u32);
    let list = Resource::new(
        move || (game.get(), from.get(), to.get(), with(), page.get()),
        |(g, f, t, w, p)| matches::history(g, parse_date(&f), parse_date(&t), w, p),
    );
    let catalog = Resource::new(|| (), |_| games::search_games(String::new(), false));

    view! {
        <Title text="Historique"/>
        <RequireUser>
            <div class="page-head">
                <a class="icon-btn" href="/" aria-label="Retour">{icon(Icon::Back)}</a>
                <h1>"Historique"</h1>
            </div>
            <div class="filters">
                <label class="field">
                    <span>"Jeu"</span>
                    <select on:change=move |ev| { let v = event_target_value(&ev); game.set((!v.is_empty()).then_some(v)); page.set(0); }>
                        <option value="">"Tous"</option>
                        <Transition fallback=|| ()>
                            {move || catalog.get().and_then(|r| r.ok()).map(|l| l.into_iter().map(|g| view! {
                                <option value=g.slug>{g.name}</option>
                            }).collect_view())}
                        </Transition>
                    </select>
                </label>
                <label class="field"><span>"Du"</span>
                    <input type="date" on:change=move |ev| { from.set(event_target_value(&ev)); page.set(0); }/></label>
                <label class="field"><span>"Au"</span>
                    <input type="date" on:change=move |ev| { to.set(event_target_value(&ev)); page.set(0); }/></label>
            </div>
            <Transition fallback=|| view! { <Loading/> }>
                {move || list.get().map(|r| match r {
                    Err(e) => view! { <ErrorBox error=e/> }.into_any(),
                    Ok(v) if v.is_empty() => view! { <p class="empty-text">"Aucune partie."</p> }.into_any(),
                    Ok(v) => {
                        let full = v.len() == 30;
                        view! {
                            <ul class="list">
                                {v.into_iter().map(|m| view! {
                                    <li class="row">
                                        <a class="row-main" href=format!("/partie/{}", m.id)>
                                            <strong>{m.game_name}
                                                {(m.status == MatchStatus::Playing).then_some(view! { <span class="badge-lead">"en cours"</span> })}
                                            </strong>
                                            <small>{format_date(m.started_at.date())} " · " {m.players.join(", ")}</small>
                                            {(!m.winners.is_empty()).then(|| view! { <small>"Gagnant : " {m.winners.join(", ")}</small> })}
                                        </a>
                                        {m.my_rank.map(|r| view! { <span class="rank" aria-label="Mon rang">{r}</span> })}
                                    </li>
                                }).collect_view()}
                            </ul>
                            <div class="actions-row">
                                <button class="btn btn-ghost" disabled=move || page.get() == 0 on:click=move |_| page.update(|p| *p -= 1)>"Plus récentes"</button>
                                <button class="btn btn-ghost" disabled=!full on:click=move |_| page.update(|p| *p += 1)>"Plus anciennes"</button>
                            </div>
                        }.into_any()
                    }
                })}
            </Transition>
        </RequireUser>
    }
}
