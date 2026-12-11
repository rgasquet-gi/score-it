// SPDX-License-Identifier: Apache-2.0
//! HTTP hardening: security headers and cross-origin request refusal.
//!
//! The Content-Security-Policy itself is set by the application shell,
//! because it carries the per-response nonce of the hydration scripts.

use axum::body::Body;
use axum::extract::{Request, State};
use axum::http::{header, HeaderMap, HeaderValue, Method, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use std::sync::Arc;

/// What the middleware needs to know about the deployment.
#[derive(Clone)]
pub struct Policy {
    /// Origin of `PUBLIC_URL` (`scheme://host[:port]`), always accepted.
    pub public_origin: Option<String>,
    /// Behind HTTPS: send `Strict-Transport-Security`.
    pub hsts: bool,
    /// Honour `X-Forwarded-Host` / `X-Forwarded-Proto` from the proxy.
    pub trust_proxy: bool,
}

impl Policy {
    pub fn new(public_url: &str, secure: bool, trust_proxy: bool) -> Arc<Self> {
        Arc::new(Policy {
            public_origin: origin_of(public_url),
            hsts: secure,
            trust_proxy,
        })
    }
}

/// `scheme://host[:port]` of a URL, lower-cased, without path.
fn origin_of(url: &str) -> Option<String> {
    let (scheme, rest) = url.split_once("://")?;
    let host = rest.split(['/', '?', '#']).next()?;
    (!host.is_empty()).then(|| format!("{}://{}", scheme, host).to_ascii_lowercase())
}

/// Refuses state-changing requests that a browser sent from another site
/// (CSRF), then adds the security headers to every response.
pub async fn layer(State(policy): State<Arc<Policy>>, req: Request<Body>, next: Next) -> Response {
    if !is_safe(req.method()) && !same_origin(req.headers(), &policy) {
        tracing::warn!(
            method = %req.method(),
            path = %req.uri().path(),
            origin = ?req.headers().get(header::ORIGIN),
            "cross-origin request refused"
        );
        let mut res =
            (StatusCode::FORBIDDEN, "Requête d'une autre origine refusée").into_response();
        add_headers(res.headers_mut(), &policy);
        return res;
    }
    let mut res = next.run(req).await;
    add_headers(res.headers_mut(), &policy);
    res
}

fn is_safe(m: &Method) -> bool {
    matches!(*m, Method::GET | Method::HEAD | Method::OPTIONS)
}

/// A request is same-origin when its `Origin` names this server. Without
/// `Origin` (non-browser clients), browsers' `Sec-Fetch-Site` is used.
fn same_origin(h: &HeaderMap, policy: &Policy) -> bool {
    let text = |name: &str| h.get(name).and_then(|v| v.to_str().ok());
    let Some(origin) = text("origin") else {
        return !matches!(text("sec-fetch-site"), Some("cross-site" | "same-site"));
    };
    let origin = origin.to_ascii_lowercase();
    if policy.public_origin.as_deref() == Some(origin.as_str()) {
        return true;
    }
    let host = policy
        .trust_proxy
        .then(|| text("x-forwarded-host"))
        .flatten()
        .or_else(|| text("host"));
    let Some(host) = host.and_then(|h| h.split(',').next()) else {
        return false;
    };
    // Compare host[:port] only: the scheme may be rewritten by a TLS proxy.
    origin
        .split_once("://")
        .is_some_and(|(_, o)| o == host.trim().to_ascii_lowercase())
}

fn add_headers(h: &mut HeaderMap, policy: &Policy) {
    let mut set = |name: &'static str, value: &'static str| {
        h.entry(name).or_insert(HeaderValue::from_static(value));
    };
    set("x-content-type-options", "nosniff");
    set("x-frame-options", "DENY");
    set("referrer-policy", "same-origin");
    set("cross-origin-opener-policy", "same-origin");
    set("cross-origin-resource-policy", "same-origin");
    set(
        "permissions-policy",
        "camera=(), microphone=(), geolocation=(), payment=(), usb=(), interest-cohort=()",
    );
    // Everything that is not the HTML shell (API, assets, errors) gets a
    // strict policy; the shell sets its own, with the script nonce.
    set(
        "content-security-policy",
        "default-src 'none'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'",
    );
    if policy.hsts {
        set(
            "strict-transport-security",
            "max-age=31536000; includeSubDomains",
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn headers(pairs: &[(&'static str, &'static str)]) -> HeaderMap {
        let mut h = HeaderMap::new();
        for (k, v) in pairs {
            h.insert(*k, HeaderValue::from_static(v));
        }
        h
    }

    #[test]
    fn origins() {
        let p = Policy::new("https://score.example.org/", true, false);
        assert_eq!(
            p.public_origin.as_deref(),
            Some("https://score.example.org")
        );
        // Same host.
        assert!(same_origin(
            &headers(&[
                ("origin", "http://127.0.0.1:3000"),
                ("host", "127.0.0.1:3000")
            ]),
            &p
        ));
        // Public URL, whatever the Host header says.
        assert!(same_origin(
            &headers(&[
                ("origin", "https://score.example.org"),
                ("host", "pod:8080")
            ]),
            &p
        ));
        // Another site.
        assert!(!same_origin(
            &headers(&[
                ("origin", "https://evil.example"),
                ("host", "127.0.0.1:3000")
            ]),
            &p
        ));
        assert!(!same_origin(
            &headers(&[("origin", "null"), ("host", "a")]),
            &p
        ));
        // No Origin: curl is accepted, a cross-site browser request is not.
        assert!(same_origin(&headers(&[("host", "a")]), &p));
        assert!(!same_origin(
            &headers(&[("sec-fetch-site", "cross-site")]),
            &p
        ));
        // X-Forwarded-Host only counts behind a trusted proxy.
        let h = headers(&[
            ("origin", "https://evil.example"),
            ("host", "pod"),
            ("x-forwarded-host", "evil.example"),
        ]);
        assert!(!same_origin(&h, &p));
        assert!(same_origin(&h, &Policy::new("", true, true)));
    }
}
