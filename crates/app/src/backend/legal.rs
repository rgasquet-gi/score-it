// SPDX-License-Identifier: Apache-2.0
//! Legal pages and data retention (GDPR).

use super::{mail, AppState, Settings};
use crate::model::LegalPageKind;
use std::io::Read;

/// Largest Markdown file accepted for a legal page.
const MAX_PAGE: u64 = 256 * 1024;

/// The operator's own text for a page, from `LEGAL_DIR`, as HTML. Read on
/// each request so that an updated ConfigMap shows without a restart.
pub fn custom_html(settings: &Settings, kind: LegalPageKind) -> Option<String> {
    let path = settings.legal_dir.join(kind.file_name());
    let file = std::fs::File::open(&path).ok()?;
    let mut src = String::new();
    if let Err(e) = file.take(MAX_PAGE).read_to_string(&mut src) {
        tracing::warn!(path = %path.display(), error = %e, "cannot read legal page");
        return None;
    }
    Some(markdown_to_html(&src))
}

/// Renders Markdown. Raw HTML is shown as text: the page is served under a
/// strict Content-Security-Policy and must not carry markup of its own.
pub fn markdown_to_html(src: &str) -> String {
    use pulldown_cmark::{html, Event, Options, Parser};
    let parser = Parser::new_ext(src, Options::ENABLE_TABLES).map(|event| match event {
        Event::Html(text) | Event::InlineHtml(text) => Event::Text(text),
        other => other,
    });
    let mut out = String::new();
    html::push_html(&mut out, parser);
    out
}

/// Days between the inactivity notice and the deletion.
fn notice_days(retention_days: u32) -> i32 {
    (retention_days / 2).min(30) as i32
}

/// Warns, then deletes, accounts unused for `ACCOUNT_RETENTION_DAYS`.
/// Administrators are kept so that an instance never loses its last one.
pub async fn enforce_retention(state: &AppState) {
    let retention = state.settings.legal.retention_days;
    if retention == 0 {
        return;
    }
    let notice = notice_days(retention);
    let warn_after = retention as i32 - notice;

    // Claimed and marked in one statement, so that several replicas never
    // send the same notice twice.
    let to_warn: Vec<(String, String)> = match sqlx::query_as(
        "UPDATE users SET inactivity_warned_at = now() WHERE id IN ( \
           SELECT id FROM users \
           WHERE inactivity_warned_at IS NULL AND NOT is_admin \
             AND last_seen_at < now() - make_interval(days => $1) \
           ORDER BY last_seen_at LIMIT 200 FOR UPDATE SKIP LOCKED) \
         RETURNING email, display_name",
    )
    .bind(warn_after)
    .fetch_all(&state.db)
    .await
    {
        Ok(rows) => rows,
        Err(e) => {
            tracing::warn!(error = %e, "retention: cannot mark inactive accounts");
            return;
        }
    };
    if state.settings.smtp.is_some() {
        for (email, name) in to_warn {
            let body = format!(
                "Bonjour {name},\n\nVous ne vous êtes pas connecté à Score It ({site}) \
                 depuis longtemps. Conformément à notre politique de confidentialité, \
                 votre compte et vos données seront supprimés dans {notice} jours.\n\n\
                 Pour les conserver, il suffit de vous connecter avant cette date.\n",
                site = state.settings.public_url,
            );
            if let Err(e) = mail::send(state, &email, "Score It — compte inactif", body).await {
                tracing::warn!(error = %e, "retention: inactivity e-mail not sent");
            }
        }
    }

    let expired: Vec<uuid::Uuid> = match sqlx::query_scalar(
        "SELECT id FROM users \
         WHERE NOT is_admin \
           AND last_seen_at < now() - make_interval(days => $1) \
           AND inactivity_warned_at < now() - make_interval(days => $2)",
    )
    .bind(retention as i32)
    .bind(notice)
    .fetch_all(&state.db)
    .await
    {
        Ok(ids) => ids,
        Err(e) => {
            tracing::warn!(error = %e, "retention: cannot list expired accounts");
            return;
        }
    };
    let mut deleted = 0;
    for id in expired {
        match super::auth::delete_user(&state.db, id).await {
            Ok(()) => deleted += 1,
            Err(e) => tracing::warn!(error = %e, "retention: deletion failed"),
        }
    }
    if deleted > 0 {
        tracing::info!(accounts = deleted, "retention: inactive accounts deleted");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markdown_escapes_html() {
        let html = markdown_to_html("# Titre\n\n<script>alert(1)</script>\n\n*ok* <b>x</b>");
        assert!(html.contains("<h1>Titre</h1>"));
        assert!(html.contains("<em>ok</em>"));
        assert!(!html.contains("<script>"));
        assert!(!html.contains("<b>"));
    }

    #[test]
    fn notice_period() {
        assert_eq!(notice_days(1095), 30);
        assert_eq!(notice_days(20), 10);
    }
}
