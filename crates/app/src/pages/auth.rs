// SPDX-License-Identifier: Apache-2.0
//! Sign-in, sign-up and password reset.
//!
//! The forms are plain HTML forms posting to server functions: they work
//! before the WebAssembly bundle has loaded.

use crate::api::account::{Login, Register, RequestPasswordReset, ResetPassword};
use crate::components::{ErrorBox, Wordmark};
use crate::use_session;
use leptos::form::ActionForm;
use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::hooks::{use_navigate, use_query_map};

/// Refreshes the session and goes home once `done` turns true.
fn go_home_when(done: impl Fn() -> bool + 'static) {
    let session = use_session();
    let navigate = use_navigate();
    Effect::new(move |_| {
        if done() {
            session.me.refetch();
            navigate("/", Default::default());
        }
    });
}

#[component]
pub fn Login() -> impl IntoView {
    let action = ServerAction::<Login>::new();
    go_home_when(move || matches!(action.value().get(), Some(Ok(_))));
    view! {
        <Title text="Connexion"/>
        <section class="auth">
            <div class="auth-brand"><Wordmark/></div>
            <h1>"Connexion"</h1>
            <ActionForm action=action attr:class="form">
                <label class="field">
                    <span>"E-mail"</span>
                    <input type="email" name="email" autocomplete="email" required inputmode="email"/>
                </label>
                <label class="field">
                    <span>"Mot de passe"</span>
                    <input type="password" name="password" autocomplete="current-password" required/>
                </label>
                {move || action.value().get().and_then(Result::err).map(|e| view! { <ErrorBox error=e/> })}
                <button class="btn btn-primary btn-block" type="submit" disabled=move || action.pending().get()>
                    {move || if action.pending().get() { "Connexion…" } else { "Se connecter" }}
                </button>
            </ActionForm>
            <p class="auth-links">
                <a href="/mot-de-passe">"Mot de passe oublié ?"</a>
                <a href="/inscription">"Créer un compte"</a>
            </p>
        </section>
    }
}

#[component]
pub fn Register() -> impl IntoView {
    let session = use_session();
    let action = ServerAction::<Register>::new();
    go_home_when(move || matches!(action.value().get(), Some(Ok(_))));
    view! {
        <Title text="Créer un compte"/>
        <section class="auth">
            <div class="auth-brand"><Wordmark/></div>
            <h1>"Créer un compte"</h1>
            <ActionForm action=action attr:class="form">
                <label class="field">
                    <span>"E-mail"</span>
                    <input type="email" name="email" autocomplete="email" required inputmode="email"/>
                </label>
                <label class="field">
                    <span>"Pseudo"</span>
                    <input type="text" name="display_name" autocomplete="nickname" required minlength="2" maxlength="32"/>
                    <small>"Visible par vos amis."</small>
                </label>
                <label class="field">
                    <span>"Mot de passe"</span>
                    <input type="password" name="password" autocomplete="new-password" required minlength="10"/>
                    <small>"10 caractères minimum."</small>
                </label>
                <label class="check">
                    <input type="checkbox" name="accept_terms" value="on" required/>
                    <span>
                        "J'accepte les " <a href="/cgu" target="_blank">"conditions d'utilisation"</a>
                        " et j'ai lu la " <a href="/confidentialite" target="_blank">"politique de confidentialité"</a> "."
                    </span>
                </label>
                <Suspense>
                    {move || {
                        let min_age = session.info.get().and_then(Result::ok).map_or(15, |i| i.min_age);
                        (min_age > 0).then(|| view! {
                            <label class="check">
                                <input type="checkbox" name="old_enough" value="on" required/>
                                <span>"J'ai " {min_age} " ans ou plus."</span>
                            </label>
                        })
                    }}
                </Suspense>
                {move || action.value().get().and_then(Result::err).map(|e| view! { <ErrorBox error=e/> })}
                <button class="btn btn-primary btn-block" type="submit" disabled=move || action.pending().get()>
                    "Créer mon compte"
                </button>
            </ActionForm>
            <p class="auth-links"><a href="/connexion">"J'ai déjà un compte"</a></p>
        </section>
    }
}

#[component]
pub fn ForgotPassword() -> impl IntoView {
    let action = ServerAction::<RequestPasswordReset>::new();
    view! {
        <Title text="Mot de passe oublié"/>
        <section class="auth">
            <h1>"Mot de passe oublié"</h1>
            <Show
                when=move || matches!(action.value().get(), Some(Ok(_)))
                fallback=move || view! {
                    <ActionForm action=action attr:class="form">
                        <p>"Indiquez votre e-mail : nous vous enverrons un lien pour choisir un nouveau mot de passe."</p>
                        <label class="field">
                            <span>"E-mail"</span>
                            <input type="email" name="email" autocomplete="email" required inputmode="email"/>
                        </label>
                        {move || action.value().get().and_then(Result::err).map(|e| view! { <ErrorBox error=e/> })}
                        <button class="btn btn-primary btn-block" type="submit">"Envoyer le lien"</button>
                    </ActionForm>
                }
            >
                <p class="notice">"Si un compte existe pour cette adresse, un e-mail vient de partir. Le lien est valable une heure."</p>
            </Show>
            <p class="auth-links"><a href="/connexion">"Retour à la connexion"</a></p>
        </section>
    }
}

#[component]
pub fn ResetPassword() -> impl IntoView {
    let action = ServerAction::<ResetPassword>::new();
    let query = use_query_map();
    let token = move || query.read().get("jeton").unwrap_or_default();
    view! {
        <Title text="Nouveau mot de passe"/>
        <section class="auth">
            <h1>"Nouveau mot de passe"</h1>
            <Show
                when=move || matches!(action.value().get(), Some(Ok(_)))
                fallback=move || view! {
                    <ActionForm action=action attr:class="form">
                        <input type="hidden" name="token" prop:value=token/>
                        <label class="field">
                            <span>"Nouveau mot de passe"</span>
                            <input type="password" name="password" autocomplete="new-password" required minlength="10"/>
                        </label>
                        {move || action.value().get().and_then(Result::err).map(|e| view! { <ErrorBox error=e/> })}
                        <button class="btn btn-primary btn-block" type="submit">"Enregistrer"</button>
                    </ActionForm>
                }
            >
                <p class="notice">"Mot de passe changé. Toutes vos sessions ont été fermées."</p>
                <a class="btn btn-primary btn-block" href="/connexion">"Se connecter"</a>
            </Show>
        </section>
    }
}
