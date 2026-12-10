// SPDX-License-Identifier: Apache-2.0
//! Counting a game: round entry with live totals, round list, results.

use crate::api::matches;
use crate::components::icons::{icon, Icon};
use crate::components::{Avatar, ErrorBox, Loading, RequireUser};
use crate::model::{MatchStatus, MatchView, SeatInput};
use crate::{error_text, share};
use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::hooks::{use_navigate, use_params_map};
use score_core::{Game, InputDef, InputKind, Mode, RoundEntry, Seat, Standing};
use std::collections::BTreeMap;
use uuid::Uuid;

#[component]
pub fn Play() -> impl IntoView {
    let params = use_params_map();
    let id = move || params.read().get("id").and_then(|s| s.parse::<Uuid>().ok());
    let loaded = Resource::new(id, |id| async move {
        match id {
            Some(id) => matches::get_match(id).await,
            None => Err(ServerFnError::ServerError("Partie introuvable.".into())),
        }
    });
    view! {
        <RequireUser>
            <Transition fallback=|| view! { <Loading/> }>
                {move || loaded.get().map(|r| match r {
                    Ok(view) => view! { <Board initial=view/> }.into_any(),
                    Err(e) => view! { <ErrorBox error=e/> }.into_any(),
                })}
            </Transition>
        </RequireUser>
    }
}

fn empty_entry(seats: usize) -> RoundEntry {
    RoundEntry {
        round: BTreeMap::new(),
        players: vec![BTreeMap::new(); seats],
    }
}

fn engine_seats(view: &MatchView) -> Vec<Seat> {
    view.seats
        .iter()
        .map(|s| Seat {
            name: s.name.clone(),
            team: s.team,
        })
        .collect()
}

fn format_score(n: f64) -> String {
    if n.fract() == 0.0 {
        format!("{n:.0}")
    } else {
        format!("{n:.1}").replace('.', ",")
    }
}

#[component]
fn Board(initial: MatchView) -> impl IntoView {
    let view_sig = RwSignal::new(initial);
    let status = move || view_sig.read().status;
    view! {
        <Title text=move || view_sig.read().game.name.clone()/>
        {move || match status() {
            MatchStatus::Finished => view! { <Results view=view_sig/> }.into_any(),
            MatchStatus::Playing if view_sig.read().can_edit => view! { <Counter view=view_sig/> }.into_any(),
            _ => view! { <ReadOnly view=view_sig/> }.into_any(),
        }}
    }
}

/// Live standing including the round being typed; falls back to the saved
/// standing (with the reason) when the draft is not valid yet.
fn preview(
    game: &Game,
    view: &MatchView,
    draft: &RoundEntry,
    index: usize,
) -> (Standing, Option<String>) {
    let seats = engine_seats(view);
    let mut rounds = view.rounds.clone();
    if index < rounds.len() {
        rounds[index] = draft.clone();
    } else {
        rounds.push(draft.clone());
    }
    match game.standings(&seats, &rounds) {
        Ok(s) => (s, None),
        Err(e) => (view.standing.clone(), Some(e.to_string())),
    }
}

#[component]
fn Counter(view: RwSignal<MatchView>) -> impl IntoView {
    // The definition does not change during a game.
    let game = StoredValue::new(Game::new(view.read_untracked().game.clone()).ok());
    let seat_count = view.read_untracked().seats.len();
    let draft = RwSignal::new(empty_entry(seat_count));
    let index = RwSignal::new(view.read_untracked().rounds.len());
    let live = Memo::new(move |_| {
        let g = game.get_value()?;
        Some(preview(&g, &view.read(), &draft.read(), index.get()))
    });
    let round_no = move || index.get() as u32 + 1;
    let label = move || {
        view.read()
            .game
            .rounds
            .label
            .clone()
            .unwrap_or_else(|| "Manche".into())
    };
    let single_sheet = move || view.read().game.rounds.max == Some(1);

    let save = Action::new(move |(i, entry): &(usize, RoundEntry)| {
        let id = view.read_untracked().id;
        matches::save_round(id, *i, entry.clone())
    });
    Effect::new(move |_| {
        if let Some(Ok(v)) = save.value().get() {
            let n = v.rounds.len();
            let seats = v.seats.len();
            view.set(v);
            draft.set(empty_entry(seats));
            index.set(n);
        }
    });
    let remove = Action::new(move |i: &usize| {
        let id = view.read_untracked().id;
        matches::delete_round(id, *i)
    });
    Effect::new(move |_| {
        if let Some(Ok(v)) = remove.value().get() {
            let n = v.rounds.len();
            let seats = v.seats.len();
            view.set(v);
            draft.set(empty_entry(seats));
            index.set(n);
        }
    });
    let finish = Action::new(move |_: &()| {
        let id = view.read_untracked().id;
        matches::finish_match(id)
    });
    Effect::new(move |_| {
        if let Some(Ok(v)) = finish.value().get() {
            view.set(v);
        }
    });

    let editing_existing = move || index.get() < view.read().rounds.len();
    let saved_finished = move || view.read().standing.finished;
    let problem = move || live.get().and_then(|(_, p)| p);

    view! {
        <div class="page-head">
            <a class="icon-btn" href="/" aria-label="Retour à l'accueil">{icon(Icon::Back)}</a>
            <div>
                <h1>{move || view.read().game.name.clone()}</h1>
                <p class="muted">
                    {move || if single_sheet() { "Décompte final".to_string() } else { format!("{} {}", label(), round_no()) }}
                    {move || match view.read().game.winner {
                        score_core::WinnerRule::Lowest => " · le plus bas gagne",
                        score_core::WinnerRule::Highest => "",
                    }}
                </p>
            </div>
        </div>

        {move || view.read().game.help.clone().map(|h| view! { <p class="hint">{h}</p> })}
        <Show when=saved_finished>
            <p class="notice">"La partie est terminée selon les règles : vous pouvez la clôturer."</p>
        </Show>

        <RoundInputs view draft index/>

        <div class="cards">
            {move || {
                let v = view.read();
                let (standing, _) = live.get().unwrap_or_else(|| (v.standing.clone(), None));
                let leaders = standing.winners.clone();
                let has_round = index.get() < standing.rounds.len();
                v.seats.iter().enumerate().map(|(i, seat)| {
                    let total = standing.totals.get(i).copied().unwrap_or(0.0);
                    let round_score = if has_round { standing.rounds[index.get()].scores.get(i).copied() } else { None };
                    let leading = leaders.contains(&i) && !v.rounds.is_empty() && v.game.mode != Mode::Cooperative;
                    view! {
                        <section class="player-card" class:leading=leading>
                            <div class="player-head">
                                <Avatar name=seat.name.clone() seat=i/>
                                <div class="player-name">
                                    <strong>{seat.name.clone()}</strong>
                                    {leading.then_some(view! { <span class="badge-lead">"en tête"</span> })}
                                    <small>"Total " {format_score(total)}</small>
                                </div>
                                {round_score.map(|s| view! {
                                    <span class="round-score" aria-label="Points de la manche">{format_score(s)}</span>
                                })}
                            </div>
                            <PlayerInputs view draft index seat=i/>
                        </section>
                    }
                }).collect_view()
            }}
        </div>

        {move || problem().map(|p| view! { <p class="warning" role="status">{p}</p> })}
        {move || save.value().get().and_then(Result::err).map(|e| view! { <ErrorBox error=e/> })}
        {move || finish.value().get().and_then(Result::err).map(|e| view! { <ErrorBox error=e/> })}

        <RoundList view index draft remove/>

        <div class="sticky-actions">
            <Show when=move || !editing_existing()
                fallback=move || view! {
                    <button class="btn btn-ghost" on:click=move |_| {
                        let n = view.read().rounds.len();
                        draft.set(empty_entry(view.read().seats.len()));
                        index.set(n);
                    }>"Annuler"</button>
                }>
                <button class="btn btn-outline" disabled=move || view.read().rounds.is_empty() || finish.pending().get()
                    on:click=move |_| { finish.dispatch(()); }>
                    "Terminer"
                </button>
            </Show>
            <button class="btn btn-ink grow"
                disabled=move || problem().is_some() || save.pending().get()
                on:click=move |_| { save.dispatch((index.get(), draft.get())); }>
                {icon(Icon::Check)}
                {move || if editing_existing() { "Corriger la manche".to_string() }
                    else if single_sheet() { "Enregistrer".to_string() }
                    else { format!("Valider la {}", label().to_lowercase()) }}
            </button>
        </div>
    }
}

/// Inputs entered once per round (taker, contract, winner…).
#[component]
fn RoundInputs(
    view: RwSignal<MatchView>,
    draft: RwSignal<RoundEntry>,
    index: RwSignal<usize>,
) -> impl IntoView {
    move || {
        let v = view.read();
        let Ok(game) = Game::new(v.game.clone()) else {
            return ().into_any();
        };
        let seats = engine_seats(&v);
        let inputs: Vec<InputDef> = v.game.round_inputs.clone();
        if inputs.is_empty() {
            return ().into_any();
        }
        let team_names: Vec<String> = v
            .game
            .teams
            .as_ref()
            .map(|t| {
                (1..=t.count)
                    .map(|n| {
                        t.names
                            .get(usize::from(n) - 1)
                            .cloned()
                            .unwrap_or(format!("Équipe {n}"))
                    })
                    .collect()
            })
            .unwrap_or_default();
        let seat_names: Vec<String> = v.seats.iter().map(|s| s.name.clone()).collect();
        view! {
            <section class="round-card">
                {inputs.into_iter().map(|input| {
                    let key = input.key.clone();
                    let visible = {
                        let game = game.clone();
                        let seats = seats.clone();
                        let key = key.clone();
                        move || game.is_visible(&key, &seats, index.get() as u32 + 1, &draft.read())
                    };
                    let get = { let key = key.clone(); move || draft.read().round.get(&key).copied() };
                    let set = { let key = key.clone(); move |v: Option<f64>| draft.update(|d| match v {
                        Some(x) => { d.round.insert(key.clone(), x); }
                        None => { d.round.remove(&key); }
                    })};
                    let options: Vec<(f64, String)> = match input.kind {
                        InputKind::Player => seat_names.iter().enumerate().map(|(i, n)| (i as f64, n.clone())).collect(),
                        InputKind::Team => team_names.iter().enumerate().map(|(i, n)| ((i + 1) as f64, n.clone())).collect(),
                        _ => input.options.iter().map(|o| (o.value, o.label.clone())).collect(),
                    };
                    view! {
                        <Show when=visible.clone()>
                            <Field input=input.clone() get=get.clone() set=set.clone() options=options.clone() id=format!("r-{key}")/>
                        </Show>
                    }
                }).collect_view()}
            </section>
        }
        .into_any()
    }
}

/// Inputs entered for one player.
#[component]
fn PlayerInputs(
    view: RwSignal<MatchView>,
    draft: RwSignal<RoundEntry>,
    index: RwSignal<usize>,
    seat: usize,
) -> impl IntoView {
    move || {
        let v = view.read();
        let Ok(game) = Game::new(v.game.clone()) else {
            return ().into_any();
        };
        let seats = engine_seats(&v);
        let inputs = v.game.player_inputs.clone();
        view! {
            <div class="player-inputs">
                {inputs.into_iter().map(|input| {
                    let key = input.key.clone();
                    let visible = {
                        let (game, seats, key) = (game.clone(), seats.clone(), key.clone());
                        move || game.is_visible(&key, &seats, index.get() as u32 + 1, &draft.read())
                    };
                    let get = { let key = key.clone(); move || draft.read().players.get(seat).and_then(|m| m.get(&key).copied()) };
                    let set = { let key = key.clone(); move |v: Option<f64>| draft.update(|d| {
                        if d.players.len() <= seat { d.players.resize(seat + 1, BTreeMap::new()); }
                        match v {
                            Some(x) => { d.players[seat].insert(key.clone(), x); }
                            None => { d.players[seat].remove(&key); }
                        }
                    })};
                    let options: Vec<(f64, String)> = input.options.iter().map(|o| (o.value, o.label.clone())).collect();
                    view! {
                        <Show when=visible.clone()>
                            <Field input=input.clone() get=get.clone() set=set.clone() options=options.clone() id=format!("p{seat}-{key}")/>
                        </Show>
                    }
                }).collect_view()}
            </div>
        }
        .into_any()
    }
}

/// One input, drawn according to its type.
#[component]
fn Field<G, S>(
    input: InputDef,
    get: G,
    set: S,
    options: Vec<(f64, String)>,
    id: String,
) -> impl IntoView
where
    G: Fn() -> Option<f64> + Clone + Send + Sync + 'static,
    S: Fn(Option<f64>) + Clone + Send + Sync + 'static,
{
    let label = input.label.clone();
    let help = input.help.clone();
    let body = match input.kind {
        InputKind::Bool => {
            let (get, set) = (get.clone(), set.clone());
            let on = move || get().unwrap_or(input.default.unwrap_or(0.0)) != 0.0;
            view! {
                <button class="toggle" class:on=on.clone() aria-pressed={ let on = on.clone(); move || on().to_string() } type="button"
                    on:click=move |_| set(Some(if on() { 0.0 } else { 1.0 }))>
                    <span class="toggle-knob"></span>
                    <span>{label.clone()}</span>
                </button>
            }
            .into_any()
        }
        InputKind::Choice | InputKind::Player | InputKind::Team => {
            let optional = input.optional || input.default.is_some();
            view! {
                <fieldset class="field-choice">
                    <legend>{label.clone()}</legend>
                    <div class="chips">
                        {options.into_iter().map(|(value, text)| {
                            let (get, set) = (get.clone(), set.clone());
                            let selected = move || get().or(input.default).is_some_and(|v| (v - value).abs() < 1e-9);
                            view! {
                                <button type="button" class="chip" class:on=selected.clone()
                                    aria-pressed={ let selected = selected.clone(); move || selected().to_string() }
                                    on:click=move |_| {
                                        if selected() && optional { set(None) } else { set(Some(value)) }
                                    }>
                                    {text}
                                </button>
                            }
                        }).collect_view()}
                    </div>
                </fieldset>
            }
            .into_any()
        }
        InputKind::Int | InputKind::Number => {
            let steps: Vec<f64> = if input.steps.is_empty() {
                vec![1.0]
            } else {
                input.steps.clone()
            };
            let clamp = {
                let (min, max) = (input.min, input.max);
                move |x: f64| {
                    let x = min.map_or(x, |m| x.max(m));
                    max.map_or(x, |m| x.min(m))
                }
            };
            let current = {
                let get = get.clone();
                let d = input.default;
                move || get().or(d)
            };
            let mut buttons: Vec<(f64, String)> = steps
                .iter()
                .rev()
                .map(|s| (-s, format!("−{}", format_score(*s))))
                .collect();
            buttons.extend(steps.iter().map(|s| (*s, format!("+{}", format_score(*s)))));
            let integer = input.kind == InputKind::Int;
            let inline = steps.len() == 1;
            view! {
                // A single step fits on one line: label, −, value, +.
                <div class="field-number" class:inline=inline>
                    <label for=id.clone()>{label.clone()}</label>
                    <div class="stepper">
                        <input id=id.clone() class="number" type="text"
                            inputmode=if integer { "numeric" } else { "decimal" }
                            placeholder=input.default.map(format_score).unwrap_or_else(|| "0".into())
                            prop:value={ let current = current.clone(); move || current().map(format_score).unwrap_or_default() }
                            on:change={ let set = set.clone(); move |ev| {
                                let raw = event_target_value(&ev).replace(',', ".").replace('−', "-");
                                let raw = raw.trim();
                                if raw.is_empty() { set(None); return; }
                                if let Ok(x) = raw.parse::<f64>() {
                                    let x = if integer { x.round() } else { x };
                                    set(Some(clamp(x)));
                                }
                            }}/>
                        <div class="steps" role="group" aria-label=format!("Ajuster {}", label)>
                            {buttons.into_iter().map(|(delta, text)| {
                                let (set, current) = (set.clone(), current.clone());
                                view! {
                                    <button type="button" class="step" class:plus={delta > 0.0}
                                        on:click=move |_| set(Some(clamp(current().unwrap_or(0.0) + delta)))>
                                        {text}
                                    </button>
                                }
                            }).collect_view()}
                        </div>
                    </div>
                </div>
            }
            .into_any()
        }
    };
    view! {
        <div class="field-wrap">
            {body}
            {help.map(|h| view! { <small class="field-help">{h}</small> })}
        </div>
    }
}

/// Rounds already saved; tap one to correct it.
#[component]
fn RoundList(
    view: RwSignal<MatchView>,
    index: RwSignal<usize>,
    draft: RwSignal<RoundEntry>,
    remove: Action<usize, Result<MatchView, ServerFnError>>,
) -> impl IntoView {
    move || {
        let v = view.read();
        if v.rounds.is_empty() || v.game.rounds.max == Some(1) {
            return ().into_any();
        }
        let label = v
            .game
            .rounds
            .label
            .clone()
            .unwrap_or_else(|| "Manche".into());
        let names: Vec<String> = v.seats.iter().map(|s| s.name.clone()).collect();
        let rows: Vec<(usize, Vec<f64>)> = v
            .standing
            .rounds
            .iter()
            .enumerate()
            .map(|(i, r)| (i, r.scores.clone()))
            .collect();
        view! {
            <details class="rounds" open=v.rounds.len() <= 6>
                <summary>{format!("{} {}", v.rounds.len(), if v.rounds.len() > 1 { format!("{}s", label.to_lowercase()) } else { label.to_lowercase() })}</summary>
                <div class="table-scroll">
                    <table>
                        <thead>
                            <tr>
                                <th scope="col">"#"</th>
                                {names.iter().map(|n| view! { <th scope="col">{n.clone()}</th> }).collect_view()}
                                <th scope="col"><span class="sr-only">"Actions"</span></th>
                            </tr>
                        </thead>
                        <tbody>
                            {rows.into_iter().map(|(i, scores)| view! {
                                <tr class:editing=move || index.get() == i>
                                    <th scope="row">{i + 1}</th>
                                    {scores.into_iter().map(|s| view! { <td>{format_score(s)}</td> }).collect_view()}
                                    <td class="row-actions">
                                        <button class="icon-btn" aria-label=format!("Corriger la manche {}", i + 1)
                                            on:click=move |_| {
                                                let entry = view.read().rounds.get(i).cloned();
                                                if let Some(e) = entry { draft.set(e); index.set(i); }
                                            }>{icon(Icon::Edit)}</button>
                                        <button class="icon-btn" aria-label=format!("Supprimer la manche {}", i + 1)
                                            on:click=move |_| { remove.dispatch(i); }>{icon(Icon::Trash)}</button>
                                    </td>
                                </tr>
                            }).collect_view()}
                        </tbody>
                    </table>
                </div>
            </details>
        }
        .into_any()
    }
}

/// A game in progress seen by a seated player who is not the organiser.
#[component]
fn ReadOnly(view: RwSignal<MatchView>) -> impl IntoView {
    move || {
        let v = view.read();
        view! {
            <div class="page-head">
                <a class="icon-btn" href="/historique" aria-label="Retour">{icon(Icon::Back)}</a>
                <div>
                    <h1>{v.game.name.clone()}</h1>
                    <p class="muted">{if v.status == MatchStatus::Abandoned { "Partie abandonnée" } else { "Partie en cours, tenue par l'organisateur" }}</p>
                </div>
            </div>
            <ol class="ranking">
                {v.seats.iter().enumerate().map(|(i, s)| view! {
                    <li class="rank-row">
                        <Avatar name=s.name.clone() seat=i small=true/>
                        <span class="grow">{s.name.clone()}</span>
                        <strong>{format_score(v.standing.totals.get(i).copied().unwrap_or(0.0))}</strong>
                    </li>
                }).collect_view()}
            </ol>
        }
    }
}

#[component]
fn Results(view: RwSignal<MatchView>) -> impl IntoView {
    let navigate = use_navigate();
    let replay = Action::new(move |_: &()| {
        let v = view.read_untracked();
        let seats: Vec<SeatInput> = v
            .seats
            .iter()
            .map(|s| SeatInput {
                user_id: s.user_id,
                guest_name: s.user_id.is_none().then(|| s.name.clone()),
                team: s.team,
            })
            .collect();
        matches::start_match(v.game.slug.clone(), seats)
    });
    Effect::new(move |_| {
        if let Some(Ok(id)) = replay.value().get() {
            navigate(&format!("/partie/{id}"), Default::default());
        }
    });

    move || {
        let v = view.read();
        let coop = v.game.mode == Mode::Cooperative;
        let mut order: Vec<usize> = (0..v.seats.len()).collect();
        order.sort_by_key(|&i| (v.standing.ranks.get(i).copied().unwrap_or(u32::MAX), i));
        let winners: Vec<String> = v
            .standing
            .winners
            .iter()
            .filter_map(|&i| v.seats.get(i).map(|s| s.name.clone()))
            .collect();
        let headline = if coop {
            if v.standing.outcome == Some(true) {
                "Victoire collective !".to_string()
            } else {
                "La table a perdu…".to_string()
            }
        } else if winners.is_empty() {
            "Personne ne gagne".to_string()
        } else if winners.len() == 1 {
            format!("{} !", winners[0])
        } else {
            format!("{} !", winners.join(" et "))
        };
        let share_text = format!(
            "{} — {} sur Score It",
            v.game.name,
            headline.trim_end_matches(" !")
        );
        let podium: Vec<usize> = order.iter().copied().take(3).collect();
        view! {
            <section class="results">
                <div class="results-hero">
                    <a class="icon-btn on-coral" href="/" aria-label="Fermer">{icon(Icon::Back)}</a>
                    <p class="overline">{v.game.name.clone()} " · " {v.rounds.len()} " manche(s)"</p>
                    <p class="victory-label">{if coop { "" } else if winners.len() > 1 { "Victoire de" } else if winners.is_empty() { "" } else { "Victoire de" }}</p>
                    <h1 class="victory">{headline}</h1>
                    {(!coop).then(|| view! {
                        <div class="podium" aria-label="Podium">
                            {podium.into_iter().map(|i| {
                                let rank = v.standing.ranks.get(i).copied().unwrap_or(0);
                                view! {
                                    <div class=format!("podium-step step-{}", rank.min(3))>
                                        {(rank == 1).then_some(view! { <span class="crown">{icon(Icon::Crown)}</span> })}
                                        <Avatar name=v.seats[i].name.clone() seat=i/>
                                        <span class="podium-name">{v.seats[i].name.clone()}</span>
                                        <span class="podium-block">
                                            <strong>{rank}</strong>
                                            <small>{format_score(v.standing.totals[i])} " pts"</small>
                                        </span>
                                    </div>
                                }
                            }).collect_view()}
                        </div>
                    })}
                </div>
                <div class="results-sheet">
                    <h2>"Classement"</h2>
                    <ol class="ranking">
                        {order.iter().map(|&i| {
                            let s = &v.seats[i];
                            view! {
                                <li class="rank-row">
                                    <span class="rank">{v.standing.ranks.get(i).copied().unwrap_or(0)}</span>
                                    <Avatar name=s.name.clone() seat=i small=true/>
                                    <span class="grow">
                                        {s.name.clone()}
                                        {s.user_id.is_none().then_some(view! { <small>" · invité, hors ELO"</small> })}
                                    </span>
                                    <span class="total">{format_score(v.standing.totals[i])}</span>
                                    {s.rating_delta.map(|d| view! {
                                        <span class="delta" class:up={d > 0} class:down={d < 0}>
                                            {if d > 0 { format!("+{d}") } else if d < 0 { format!("−{}", -d) } else { "=".into() }}
                                        </span>
                                    })}
                                </li>
                            }
                        }).collect_view()}
                    </ol>
                    {move || replay.value().get().and_then(Result::err).map(|e| view! { <p class="error">{error_text(&e)}</p> })}
                    <div class="actions-row">
                        <button class="btn btn-outline grow" on:click={ let t = share_text.clone(); move |_| share(t.clone()) }>
                            {icon(Icon::Share)} "Partager"
                        </button>
                        <button class="btn btn-ink grow" disabled=move || replay.pending().get()
                            on:click=move |_| { replay.dispatch(()); }>"Rejouer"</button>
                    </div>
                </div>
            </section>
        }
    }
}
