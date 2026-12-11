// SPDX-License-Identifier: Apache-2.0
//! Score It server: serves the web application and its API.

mod catalog;
mod config;
mod security;

use app::backend::AppState;
use app::{shell, App};
use axum::routing::get;
use axum::Router;
use leptos::prelude::*;
use leptos_axum::{generate_route_list, LeptosRoutes};
use std::net::SocketAddr;
use std::sync::Arc;
use tower_http::compression::CompressionLayer;
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::services::ServeDir;
use tower_http::timeout::TimeoutLayer;
use tower_http::trace::TraceLayer;

/// Largest accepted request body.
const MAX_BODY: usize = 256 * 1024;

#[tokio::main]
async fn main() {
    // `score-it healthcheck`: used by container health checks, where the
    // minimal image has no curl.
    if std::env::args().nth(1).as_deref() == Some("healthcheck") {
        std::process::exit(healthcheck().await);
    }

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,sqlx=warn,tower_http=info".into()),
        )
        .init();

    if let Err(e) = run().await {
        tracing::error!("{e}");
        std::process::exit(1);
    }
}

async fn run() -> Result<(), String> {
    let cfg = config::Config::from_env()?;
    let conf = get_configuration(None).map_err(|e| format!("leptos configuration: {e}"))?;
    let leptos_options = conf.leptos_options;
    let addr = leptos_options.site_addr;

    let db = sqlx::postgres::PgPoolOptions::new()
        .max_connections(cfg.db_max_connections)
        .acquire_timeout(std::time::Duration::from_secs(10))
        .connect(&cfg.database_url)
        .await
        .map_err(|e| format!("cannot connect to the database: {e}"))?;
    sqlx::migrate!("./migrations")
        .run(&db)
        .await
        .map_err(|e| format!("database migration failed: {e}"))?;

    let missing = cfg.legal.missing();
    if !missing.is_empty() {
        tracing::warn!(
            "legal pages incomplete (French law requires them in production), set: {}",
            missing.join(", ")
        );
    }
    let (catalog, errors) = catalog::load(&cfg.games_dir)?;
    tracing::info!(games = catalog.len(), dir = %cfg.games_dir.display(), "game catalog loaded");
    let state = AppState {
        db: db.clone(),
        catalog: Arc::new(std::sync::RwLock::new(catalog)),
        catalog_errors: Arc::new(std::sync::RwLock::new(errors)),
        settings: Arc::new(cfg.settings()),
    };
    catalog::watch(state.clone(), cfg.games_dir.clone());
    // Computed now so the first unknown-account sign-in is not slower.
    tokio::task::spawn_blocking(app::backend::auth::dummy_hash);
    tokio::spawn(housekeeping(state.clone()));

    let routes = generate_route_list(App);
    let mut router = Router::new()
        .route("/healthz", get(|| async { "ok" }))
        .route("/readyz", get(readyz).with_state(db.clone()));
    if cfg.branding_dir.is_dir() {
        router = router.nest_service("/branding", ServeDir::new(&cfg.branding_dir));
    } else {
        tracing::warn!("no branding directory: using the text wordmark");
    }
    let policy = security::Policy::new(&cfg.public_url, cfg.secure_cookies, cfg.trust_proxy);
    let context_state = state.clone();
    let router = router
        .leptos_routes_with_context(
            &leptos_options,
            routes,
            move || provide_context(context_state.clone()),
            {
                let options = leptos_options.clone();
                move || shell(options.clone())
            },
        )
        .fallback(leptos_axum::file_and_error_handler(shell))
        .with_state(leptos_options)
        .layer(CompressionLayer::new())
        // Forms and rounds are a few kilobytes: refuse anything larger (413).
        .layer(RequestBodyLimitLayer::new(MAX_BODY))
        .layer(TimeoutLayer::with_status_code(
            axum::http::StatusCode::REQUEST_TIMEOUT,
            std::time::Duration::from_secs(30),
        ))
        .layer(axum::middleware::from_fn_with_state(
            policy,
            security::layer,
        ))
        .layer(TraceLayer::new_for_http());

    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .map_err(|e| format!("cannot listen on {addr}: {e}"))?;
    tracing::info!("listening on http://{addr}");
    axum::serve(
        listener,
        router.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown())
    .await
    .map_err(|e| e.to_string())
}

/// Calls `/healthz` on the local server (or `HEALTHCHECK_URL`, a plain
/// `http://host:port/path`); exit code 0 when it answers 200.
async fn healthcheck() -> i32 {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let url = std::env::var("HEALTHCHECK_URL").unwrap_or_else(|_| {
        let addr = std::env::var("LEPTOS_SITE_ADDR").unwrap_or_else(|_| "127.0.0.1:8080".into());
        let port = addr.rsplit(':').next().unwrap_or("8080").to_string();
        format!("http://127.0.0.1:{port}/healthz")
    });
    let Some(rest) = url.strip_prefix("http://") else {
        return 2;
    };
    let (host_port, path) = rest
        .split_once('/')
        .map_or((rest, "/".to_string()), |(h, p)| (h, format!("/{p}")));
    let host_port = if host_port.contains(':') {
        host_port.to_string()
    } else {
        format!("{host_port}:80")
    };
    let host = host_port
        .rsplit_once(':')
        .map_or(host_port.as_str(), |(h, _)| h)
        .to_string();
    let check = async {
        let mut s = tokio::net::TcpStream::connect(&host_port).await?;
        let req = format!("GET {path} HTTP/1.0\r\nHost: {host}\r\n\r\n");
        s.write_all(req.as_bytes()).await?;
        let mut buf = Vec::new();
        s.read_to_end(&mut buf).await?;
        Ok::<bool, std::io::Error>(
            buf.starts_with(b"HTTP/1.1 200") || buf.starts_with(b"HTTP/1.0 200"),
        )
    };
    match tokio::time::timeout(std::time::Duration::from_secs(3), check).await {
        Ok(Ok(true)) => 0,
        _ => 1,
    }
}

/// Ready when the database answers.
async fn readyz(
    axum::extract::State(db): axum::extract::State<sqlx::PgPool>,
) -> (axum::http::StatusCode, &'static str) {
    match sqlx::query("SELECT 1").execute(&db).await {
        Ok(_) => (axum::http::StatusCode::OK, "ready"),
        Err(_) => (
            axum::http::StatusCode::SERVICE_UNAVAILABLE,
            "database unavailable",
        ),
    }
}

/// Removes expired sessions, reset links and old sign-in attempts, and
/// applies the retention period of inactive accounts.
async fn housekeeping(state: AppState) {
    let db = state.db.clone();
    let mut tick = tokio::time::interval(std::time::Duration::from_secs(3600));
    loop {
        tick.tick().await;
        for q in [
            "DELETE FROM sessions WHERE expires_at < now()",
            "DELETE FROM password_resets WHERE expires_at < now() - interval '1 day'",
            "DELETE FROM login_attempts WHERE at < now() - interval '1 day'",
        ] {
            if let Err(e) = sqlx::query(q).execute(&db).await {
                tracing::warn!(error = %e, "housekeeping failed");
            }
        }
        app::backend::legal::enforce_retention(&state).await;
    }
}

/// Stops on Ctrl+C or SIGTERM (sent by Podman and Kubernetes).
async fn shutdown() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let term = async {
        if let Ok(mut s) = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            s.recv().await;
        }
    };
    #[cfg(not(unix))]
    let term = std::future::pending::<()>();
    tokio::select! {
        () = ctrl_c => {},
        () = term => {},
    }
    tracing::info!("shutting down");
}
