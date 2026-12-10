// SPDX-License-Identifier: Apache-2.0
//! Choosing the players before a game.

use crate::api::{games, matches, social};
use crate::components::icons::{icon, Icon};
use crate::components::{Avatar, ErrorBox, Loading, RequireUser};
use crate::model::SeatInput;
use crate::{error_text, use_session};
use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::hooks::{use_navigate, use_params_map};
use score_core::{GameDef, Mode};
use uuid::Uuid;

#[derive(Clone, Debug, PartialEq)]
struct SeatDraft {
    user_id: Option<Uuid>,
    name: String,
    team: Option<u8>,
}

#[component]
pub fn NewMatch() -> impl IntoView {
    let params = use_params_map();
    let slug = move || params.read().get("slug").unwrap_or_default();
    let game = Resource::new(slug, games::game_definition);
    view! {
        <RequireUser>
            <Transition fallback=|| view! { <Loading/> }>
                {move || game.get().map(|r| match r {
                    Ok(def) => view! { <SeatPicker def/> }.into_any(),
                    Err(e) => view! { <ErrorBox error=e/> }.into_any(),
                })}
            </Transition>
        </RequireUser>
    }
}

#[component]
fn SeatPicker(def: GameDef) -> impl IntoView {
    let session = use_session();
    let navigate = use_navigate();
    let me = session.user();
    let teams = if def.mode == Mode::Teams {
        def.teams.as_ref().map(|t| t.count).unwrap_or(2)
    } else {
        0
    };
    let team_names: Vec<String> = (1..=teams)
        .map(|t| {
            def.teams
                .as_ref()
                .and_then(|d| d.names.get(usize::from(t) - 1).cloned())
                .unwrap_or_else(|| format!("Équipe {t}"))
        })
        .collect();
    let team_names = StoredValue::new(team_names);
    let seats = RwSignal::new(
        me.map(|m| {
            vec![SeatDraft {
                user_id: Some(m.id),
                name: m.display_name,
                team: (teams > 0).then_some(1),
            }]
        })
        .unwrap_or_default(),
    );
    let friends = Resource::new(|| (), |_| social::list_friends());
    let guest = RwSignal::new(String::new());
    let (min, max) = (def.players.min as usize, def.players.max as usize);
    let slug = StoredValue::new(def.slug.clone());

    let start = Action::new(move |seats: &Vec<SeatDraft>| {
        let inputs: Vec<SeatInput> = seats
            .iter()
            .map(|s| SeatInput {
                user_id: s.user_id,
                guest_name: s.user_id.is_none().then(|| s.name.clone()),
                team: s.team,
            })
            .collect();
        matches::start_match(slug.get_value(), inputs)
    });
    Effect::new(move |_| {
        if let Some(Ok(id)) = start.value().get() {
            navigate(&format!("/partie/{id}"), Default::default());
        }
    });

    let add_guest = move || {
        let name = guest.get().trim().to_string();
        if name.chars().count() >= 2 && seats.read().len() < max {
            seats.update(|s| {
                let team = (teams > 0).then(|| (s.len() % usize::from(teams)) as u8 + 1);
                s.push(SeatDraft {
                    user_id: None,
                    name,
                    team,
                });
            });
            guest.set(String::new());
        }
    };
    let toggle_friend = move |id: Uuid, name: String| {
        seats.update(|s| {
            if let Some(i) = s.iter().position(|x| x.user_id == Some(id)) {
                s.remove(i);
            } else if s.len() < max {
                let team = (teams > 0).then(|| (s.len() % usize::from(teams)) as u8 + 1);
                s.push(SeatDraft {
                    user_id: Some(id),
                    name,
                    team,
                });
            }
        });
    };

    view! {
        <Title text=def.name.clone()/>
        <div class="page-head">
            <a class="icon-btn" href="/jeux" aria-label="Retour">{icon(Icon::Back)}</a>
            <div>
                <h1>{def.name.clone()}</h1>
                <p class="muted">{min} " à " {max} " joueurs"</p>
            </div>
        </div>
        {def.help.clone().map(|h| view! { <p class="hint">{h}</p> })}

        <h2>"Autour de la table"</h2>
        <ul class="seats">
            {move || seats.get().into_iter().enumerate().map(|(i, s)| {
                view! {
                    <li class="seat-row">
                        <Avatar name=s.name.clone() seat=i/>
                        <span class="seat-name">
                            {s.name.clone()}
                            {s.user_id.is_none().then_some(view! { <small>" · invité"</small> })}
                        </span>
                        {(teams > 0).then(|| view! {
                            <label class="sr-only" for=format!("team-{i}")>"Équipe de " {s.name.clone()}</label>
                            <select id=format!("team-{i}") class="team-select"
                                on:change=move |ev| {
                                    let t = event_target_value(&ev).parse().ok();
                                    seats.update(|v| if let Some(x) = v.get_mut(i) { x.team = t; });
                                }>
                                {team_names.get_value().into_iter().enumerate().map(|(t, n)| {
                                    let value = t as u8 + 1;
                                    view! { <option value=value.to_string() selected=s.team == Some(value)>{n}</option> }
                                }).collect_view()}
                            </select>
                        })}
                        // The organiser may also just keep the score without playing.
                        <button class="icon-btn" aria-label=format!("Retirer {}", s.name)
                            on:click=move |_| seats.update(|v| { v.remove(i); })>
                            {icon(Icon::Trash)}
                        </button>
                    </li>
                }
            }).collect_view()}
        </ul>

        <form class="inline-form" on:submit=move |ev| { ev.prevent_default(); add_guest(); }>
            <label class="sr-only" for="guest">"Nom de l'invité"</label>
            <input id="guest" type="text" placeholder="Ajouter un invité" maxlength="32"
                prop:value=move || guest.get() on:input=move |ev| guest.set(event_target_value(&ev))/>
            <button class="btn btn-ghost" type="submit">{icon(Icon::Plus)} "Ajouter"</button>
        </form>

        <Transition fallback=|| ()>
            {move || friends.get().and_then(|r| r.ok()).filter(|f| !f.friends.is_empty()).map(|f| view! {
                <h2>"Vos amis"</h2>
                <div class="chips">
                    {f.friends.into_iter().map(|p| {
                        let id = p.id;
                        let name = p.display_name.clone();
                        let selected = move || seats.read().iter().any(|s| s.user_id == Some(id));
                        view! {
                            <button class="chip" class:on=selected aria-pressed=move || selected().to_string()
                                on:click=move |_| toggle_friend(id, name.clone())>
                                {p.display_name}
                            </button>
                        }
                    }).collect_view()}
                </div>
            })}
        </Transition>

        {move || start.value().get().and_then(Result::err).map(|e| view! { <p class="error" role="alert">{error_text(&e)}</p> })}
        <div class="sticky-actions">
            <button class="btn btn-ink btn-block"
                disabled=move || { let n = seats.read().len(); n < min || n > max || start.pending().get() }
                on:click=move |_| { start.dispatch(seats.get()); }>
                {move || {
                    let n = seats.read().len();
                    if n < min { format!("Encore {} joueur(s)", min - n) } else { "Commencer la partie".to_string() }
                }}
            </button>
        </div>
    }
}
