// SPDX-License-Identifier: Apache-2.0
//! Profile: badges, statistics, collections, settings and personal data.

use crate::api::account::{self, ChangePassword, DeleteAccount, UpdateProfile};
use crate::api::{games, social};
use crate::components::icons::{icon, Icon};
use crate::components::{initials, ErrorBox, Loading, RequireUser};
use crate::model::{Me, AVATARS};
use crate::{error_text, use_session};
use leptos::form::ActionForm;
use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::hooks::use_navigate;

#[component]
pub fn Profile() -> impl IntoView {
    let session = use_session();
    view! {
        <Title text="Profil"/>
        <RequireUser>
            {move || session.user().map(|me| view! { <ProfileBody me/> })}
        </RequireUser>
    }
}

#[component]
fn ProfileBody(me: Me) -> impl IntoView {
    let session = use_session();
    let navigate = use_navigate();
    let badges = Resource::new(|| (), |_| social::my_badges());
    let stats = Resource::new(|| (), |_| social::my_stats());
    let owned = Resource::new(|| (), |_| games::my_games("owned".into()));
    let wishlist = Resource::new(|| (), |_| games::my_games("wishlist".into()));
    let logout = Action::new(|_: &()| account::logout());
    let nav = navigate.clone();
    Effect::new(move |_| {
        if let Some(Ok(())) = logout.value().get() {
            session.me.refetch();
            nav("/", Default::default());
        }
    });
    let year = time::OffsetDateTime::now_utc().year().to_string();

    view! {
        <section class="profile-head">
            <span class="avatar avatar-xl">{initials(&me.display_name)}</span>
            <div>
                <h1>{me.display_name.clone()}</h1>
                <p class="muted">{me.rating} " ELO · " {me.email.clone()}</p>
            </div>
        </section>
        <a class="resume" href=format!("/recap/{year}")>
            <span class="resume-icon">{icon(Icon::Star)}</span>
            <span class="resume-text"><span class="overline">"Récap"</span><strong>"Mon année " {year.clone()}</strong></span>
            {icon(Icon::Chevron)}
        </a>

        <h2>"Badges"</h2>
        <Transition fallback=|| view! { <Loading/> }>
            {move || badges.get().map(|r| match r {
                Err(e) => view! { <ErrorBox error=e/> }.into_any(),
                Ok(list) => view! {
                    <ul class="badges">
                        {list.into_iter().map(|b| {
                            let pct = b.progress.0 * 100 / b.progress.1.max(1);
                            view! {
                                <li class="badge" class:earned=b.earned>
                                    <span class="badge-icon">{icon(if b.earned { Icon::Trophy } else { Icon::Star })}</span>
                                    <strong>{b.label}</strong>
                                    <small>{b.description}</small>
                                    {(!b.earned).then(|| view! {
                                        <span class="progress" role="progressbar" aria-valuenow=b.progress.0 aria-valuemax=b.progress.1>
                                            <span style=format!("width:{pct}%")></span>
                                        </span>
                                    })}
                                </li>
                            }
                        }).collect_view()}
                    </ul>
                }.into_any(),
            })}
        </Transition>

        <h2>"Par jeu"</h2>
        <Transition fallback=|| view! { <Loading/> }>
            {move || stats.get().and_then(|r| r.ok()).map(|list| if list.is_empty() {
                view! { <p class="empty-text">"Vos statistiques apparaîtront après votre première partie."</p> }.into_any()
            } else {
                view! {
                    <ul class="list">
                        {list.into_iter().map(|s| view! {
                            <li class="row">
                                <span class="row-main"><strong>{s.game_name}</strong>
                                    <small>{s.played} " parties · " {s.wins} " victoires"</small></span>
                                {s.rating.map(|r| view! { <span class="elo"><strong>{r}</strong><small>"ELO"</small></span> })}
                            </li>
                        }).collect_view()}
                    </ul>
                }.into_any()
            })}
        </Transition>

        <h2>"Ma ludothèque"</h2>
        <Transition fallback=|| ()>
            {move || {
                let o = owned.get().and_then(|r| r.ok()).unwrap_or_default();
                let w = wishlist.get().and_then(|r| r.ok()).unwrap_or_default();
                view! {
                    <p class="muted">
                        {if o.is_empty() { "Aucun jeu possédé noté.".to_string() } else { o.iter().map(|g| g.name.clone()).collect::<Vec<_>>().join(", ") }}
                    </p>
                    {(!w.is_empty()).then(|| view! { <p class="muted">"Envies : " {w.iter().map(|g| g.name.clone()).collect::<Vec<_>>().join(", ")}</p> })}
                }
            }}
        </Transition>

        <EditProfile me=me.clone()/>
        <Security/>
        <MyData/>

        {me.is_admin.then_some(view! { <a class="btn btn-ghost btn-block" href="/admin">"Tableau de bord admin"</a> })}
        <button class="btn btn-outline btn-block" on:click=move |_| { logout.dispatch(()); }>"Se déconnecter"</button>
        <p class="version muted">
            <span>{move || {
                let version = session.info.get().and_then(|r| r.ok()).map(|i| i.version).unwrap_or_default();
                format!("Score It {version}")
            }}</span>
            " · "
            <a href="https://rgasquet-gi.github.io/score-it/">"Aide"</a>
        </p>
    }
}

#[component]
fn EditProfile(me: Me) -> impl IntoView {
    let session = use_session();
    let action = ServerAction::<UpdateProfile>::new();
    Effect::new(move |_| {
        if let Some(Ok(_)) = action.value().get() {
            session.me.refetch();
        }
    });
    view! {
        <details class="panel">
            <summary>"Modifier mon profil"</summary>
            <ActionForm action=action attr:class="form">
                <label class="field"><span>"Pseudo"</span>
                    <input name="display_name" required minlength="2" maxlength="32" value=me.display_name.clone()/></label>
                <label class="field"><span>"Prénom (facultatif)"</span>
                    <input name="first_name" maxlength="64" value=me.first_name.clone().unwrap_or_default()/></label>
                <label class="field"><span>"Nom (facultatif)"</span>
                    <input name="last_name" maxlength="64" value=me.last_name.clone().unwrap_or_default()/></label>
                <label class="field"><span>"Date de naissance (facultatif)"</span>
                    <input name="birth_date" type="date" value=me.birth_date.map(|d| d.to_string()).unwrap_or_default()/></label>
                <fieldset class="field-choice">
                    <legend>"Avatar"</legend>
                    <div class="chips">
                        {AVATARS.iter().map(|a| view! {
                            <label class="chip">
                                <input type="radio" name="avatar" value=*a checked=me.avatar == *a/>
                                {*a}
                            </label>
                        }).collect_view()}
                    </div>
                </fieldset>
                <label class="check">
                    <input type="hidden" name="is_public" value="false"/>
                    <input type="checkbox" name="is_public" value="true" checked=me.is_public/>
                    <span>"Profil public (recherche et classement « Tout le monde »)"</span>
                </label>
                {move || action.value().get().map(|r| match r {
                    Ok(_) => view! { <p class="notice">"Profil enregistré."</p> }.into_any(),
                    Err(e) => view! { <ErrorBox error=e/> }.into_any(),
                })}
                <button class="btn btn-primary btn-block" type="submit">"Enregistrer"</button>
            </ActionForm>
        </details>
    }
}

#[component]
fn Security() -> impl IntoView {
    let action = ServerAction::<ChangePassword>::new();
    view! {
        <details class="panel">
            <summary>"Mot de passe"</summary>
            <ActionForm action=action attr:class="form">
                <label class="field"><span>"Mot de passe actuel"</span>
                    <input type="password" name="current" autocomplete="current-password" required/></label>
                <label class="field"><span>"Nouveau mot de passe"</span>
                    <input type="password" name="new" autocomplete="new-password" required minlength="10"/></label>
                {move || action.value().get().map(|r| match r {
                    Ok(()) => view! { <p class="notice">"Mot de passe changé. Vos autres sessions sont fermées."</p> }.into_any(),
                    Err(e) => view! { <ErrorBox error=e/> }.into_any(),
                })}
                <button class="btn btn-primary btn-block" type="submit">"Changer le mot de passe"</button>
            </ActionForm>
        </details>
    }
}

/// RGPD: export and deletion.
#[component]
fn MyData() -> impl IntoView {
    let session = use_session();
    let navigate = use_navigate();
    let export = Action::new(|_: &()| account::export_my_data());
    let delete = ServerAction::<DeleteAccount>::new();
    Effect::new(move |_| {
        if let Some(Ok(())) = delete.value().get() {
            session.me.refetch();
            navigate("/", Default::default());
        }
    });
    let download_href = move || {
        export.value().get().and_then(|r| r.ok()).map(|json| {
            let encoded: String = json
                .bytes()
                .map(|b| {
                    if b.is_ascii_alphanumeric() {
                        (b as char).to_string()
                    } else {
                        format!("%{b:02X}")
                    }
                })
                .collect();
            format!("data:application/json;charset=utf-8,{encoded}")
        })
    };
    view! {
        <details class="panel">
            <summary>"Mes données"</summary>
            <p>
                "Téléchargez tout ce que Score It conserve sur vous, ou supprimez votre compte. "
                "Le détail est dans la " <a href="/confidentialite">"politique de confidentialité"</a> "."
            </p>
            <button class="btn btn-ghost btn-block" on:click=move |_| { export.dispatch(()); }>"Préparer l'export"</button>
            {move || download_href().map(|href| view! {
                <a class="btn btn-primary btn-block" href=href download="score-it-mes-donnees.json">"Télécharger (JSON)"</a>
            })}
            {move || export.value().get().and_then(Result::err).map(|e| view! { <p class="error">{error_text(&e)}</p> })}
            <ActionForm action=delete attr:class="form danger-zone">
                <p><strong>"Supprimer mon compte"</strong> " — définitif. Vos parties restent pour les autres joueurs, sous le nom « Ancien joueur »."</p>
                <label class="field"><span>"Mot de passe"</span>
                    <input type="password" name="password" autocomplete="current-password" required/></label>
                {move || delete.value().get().and_then(Result::err).map(|e| view! { <ErrorBox error=e/> })}
                <button class="btn btn-danger btn-block" type="submit">"Supprimer définitivement"</button>
            </ActionForm>
        </details>
    }
}
