// SPDX-License-Identifier: Apache-2.0
//! Score It web application.

pub mod api;
#[cfg(feature = "ssr")]
pub mod backend;
mod components;
pub mod model;
mod pages;

use components::{BottomNav, Header};
use leptos::prelude::*;
use leptos_meta::{provide_meta_context, Link, Meta, MetaTags, Stylesheet, Title};
use leptos_router::components::{Route, Router, Routes};
use leptos_router::path;
use model::{AppInfo, Me};

/// The HTML document around the application, rendered on the server.
pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="fr">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover"/>
                <meta name="theme-color" content="#FF5E56"/>
                <AutoReload options=options.clone()/>
                <HydrationScripts options/>
                <MetaTags/>
            </head>
            <body>
                <App/>
            </body>
        </html>
    }
}

/// Signed-in user and instance information, shared by every page.
#[derive(Clone, Copy)]
pub struct Session {
    pub me: Resource<Result<Option<Me>, ServerFnError>>,
    pub info: Resource<Result<AppInfo, ServerFnError>>,
}

impl Session {
    pub fn user(&self) -> Option<Me> {
        self.me.get().and_then(|r| r.ok()).flatten()
    }
}

pub fn use_session() -> Session {
    expect_context::<Session>()
}

/// Text of an error, as shown to the user.
pub fn error_text(e: &ServerFnError) -> String {
    match e {
        ServerFnError::ServerError(s) => s.clone(),
        ServerFnError::Request(_) => {
            "Impossible de joindre le serveur. Vérifiez votre connexion.".into()
        }
        _ => "Une erreur est survenue. Réessayez.".into(),
    }
}

/// Opens the phone's share sheet, or copies the text when sharing is not
/// available.
pub fn share(text: String) {
    #[cfg(feature = "hydrate")]
    {
        use wasm_bindgen::{JsCast, JsValue};
        let Some(window) = web_sys::window() else {
            return;
        };
        let navigator: JsValue = window.navigator().into();
        let data = js_sys::Object::new();
        let _ = js_sys::Reflect::set(&data, &"title".into(), &"Score It".into());
        let _ = js_sys::Reflect::set(&data, &"text".into(), &text.as_str().into());
        let share = js_sys::Reflect::get(&navigator, &"share".into()).ok();
        if let Some(f) = share.and_then(|f| f.dyn_into::<js_sys::Function>().ok()) {
            let _ = f.call1(&navigator, &data);
            return;
        }
        if let Ok(clipboard) = js_sys::Reflect::get(&navigator, &"clipboard".into()) {
            if let Ok(write) = js_sys::Reflect::get(&clipboard, &"writeText".into()) {
                if let Ok(write) = write.dyn_into::<js_sys::Function>() {
                    let _ = write.call1(&clipboard, &text.as_str().into());
                }
            }
        }
    }
    #[cfg(not(feature = "hydrate"))]
    let _ = text;
}

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();
    let session = Session {
        me: Resource::new(|| (), |_| api::account::get_me()),
        info: Resource::new(|| (), |_| api::account::get_app_info()),
    };
    provide_context(session);

    view! {
        <Stylesheet id="leptos" href="/pkg/score-it.css"/>
        <Title formatter=|t: String| if t.is_empty() { "Score It".to_string() } else { format!("{t} · Score It") }/>
        <Meta name="description" content="Comptez les points de vos jeux de société."/>
        <Link rel="manifest" href="/manifest.webmanifest"/>
        <Link rel="icon" href="/branding/icon-32.png"/>
        <Link rel="apple-touch-icon" href="/branding/icon-180.png"/>
        <Router>
            <div class="app">
                <Header/>
                <main class="page">
                    <Routes fallback=|| view! { <pages::NotFound/> }>
                        <Route path=path!("") view=pages::home::Home/>
                        <Route path=path!("connexion") view=pages::auth::Login/>
                        <Route path=path!("inscription") view=pages::auth::Register/>
                        <Route path=path!("mot-de-passe") view=pages::auth::ForgotPassword/>
                        <Route path=path!("reinitialiser") view=pages::auth::ResetPassword/>
                        <Route path=path!("jeux") view=pages::games::Catalog/>
                        <Route path=path!("nouvelle-partie/:slug") view=pages::new_match::NewMatch/>
                        <Route path=path!("partie/:id") view=pages::play::Play/>
                        <Route path=path!("historique") view=pages::history::History/>
                        <Route path=path!("classement") view=pages::leaderboard::Leaderboard/>
                        <Route path=path!("amis") view=pages::friends::Friends/>
                        <Route path=path!("profil") view=pages::profile::Profile/>
                        <Route path=path!("recap/:year") view=pages::recap::RecapPage/>
                        <Route path=path!("admin") view=pages::admin::Admin/>
                    </Routes>
                </main>
                <BottomNav/>
            </div>
        </Router>
    }
}
