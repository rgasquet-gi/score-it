// SPDX-License-Identifier: Apache-2.0
//! Friends: requests, search, list.

use crate::api::social;
use crate::components::icons::{icon, Icon};
use crate::components::{Avatar, ErrorBox, Loading, RequireUser};
use crate::model::PlayerCard;
use leptos::prelude::*;
use leptos_meta::Title;
use uuid::Uuid;

#[component]
pub fn Friends() -> impl IntoView {
    let list = Resource::new(|| (), |_| social::list_friends());
    let query = RwSignal::new(String::new());
    let found = Resource::new(move || query.get(), social::search_players);
    let add = Action::new(|id: &Uuid| social::add_friend(*id));
    let remove = Action::new(|id: &Uuid| social::remove_friend(*id));
    Effect::new(move |_| {
        if add.version().get() > 0 || remove.version().get() > 0 {
            list.refetch();
        }
    });

    let row = move |p: PlayerCard, i: usize, actions: AnyView| {
        view! {
            <li class="rank-row">
                <Avatar name=p.display_name.clone() seat=i small=true/>
                <span class="grow"><strong>{p.display_name}</strong><small>{p.rating} " ELO"</small></span>
                {actions}
            </li>
        }
    };

    view! {
        <Title text="Amis"/>
        <RequireUser>
            <h1>"Amis"</h1>
            <div class="search">
                {icon(Icon::Search)}
                <label class="sr-only" for="player-search">"Chercher un joueur"</label>
                <input id="player-search" type="search" placeholder="Chercher un joueur par pseudo"
                    prop:value=move || query.get() on:input=move |ev| query.set(event_target_value(&ev))/>
            </div>
            <Transition fallback=|| ()>
                {move || found.get().and_then(|r| r.ok()).filter(|v| !v.is_empty()).map(|v| view! {
                    <ul class="ranking">
                        {v.into_iter().enumerate().map(|(i, p)| {
                            let id = p.id;
                            row(p, i, view! {
                                <button class="btn btn-small" on:click=move |_| { add.dispatch(id); }>"Ajouter"</button>
                            }.into_any())
                        }).collect_view()}
                    </ul>
                })}
            </Transition>
            {move || add.value().get().and_then(Result::err).map(|e| view! { <ErrorBox error=e/> })}

            <Transition fallback=|| view! { <Loading/> }>
                {move || list.get().map(|r| match r {
                    Err(e) => view! { <ErrorBox error=e/> }.into_any(),
                    Ok(f) => view! {
                        {(!f.incoming.is_empty()).then(|| view! {
                            <h2>"Demandes reçues"</h2>
                            <ul class="ranking">
                                {f.incoming.into_iter().enumerate().map(|(i, p)| {
                                    let id = p.id;
                                    row(p, i, view! {
                                        <button class="btn btn-small" on:click=move |_| { add.dispatch(id); }>"Accepter"</button>
                                        <button class="icon-btn" aria-label="Refuser" on:click=move |_| { remove.dispatch(id); }>{icon(Icon::Trash)}</button>
                                    }.into_any())
                                }).collect_view()}
                            </ul>
                        })}
                        <h2>"Mes amis"</h2>
                        {if f.friends.is_empty() {
                            view! { <p class="empty-text">"Cherchez vos partenaires de jeu par leur pseudo pour les ajouter."</p> }.into_any()
                        } else {
                            view! {
                                <ul class="ranking">
                                    {f.friends.into_iter().enumerate().map(|(i, p)| {
                                        let id = p.id;
                                        let name = p.display_name.clone();
                                        row(p, i, view! {
                                            <a class="btn btn-small btn-ghost" href=format!("/historique?avec={id}")>"Parties"</a>
                                            <button class="icon-btn" aria-label=format!("Retirer {name}") on:click=move |_| { remove.dispatch(id); }>{icon(Icon::Trash)}</button>
                                        }.into_any())
                                    }).collect_view()}
                                </ul>
                            }.into_any()
                        }}
                        {(!f.outgoing.is_empty()).then(|| view! {
                            <h2>"En attente"</h2>
                            <ul class="ranking">
                                {f.outgoing.into_iter().enumerate().map(|(i, p)| {
                                    let id = p.id;
                                    row(p, i, view! {
                                        <button class="btn btn-small btn-ghost" on:click=move |_| { remove.dispatch(id); }>"Annuler"</button>
                                    }.into_any())
                                }).collect_view()}
                            </ul>
                        })}
                    }.into_any(),
                })}
            </Transition>
        </RequireUser>
    }
}
