// SPDX-License-Identifier: Apache-2.0
//! Outgoing e-mail (password reset, inactivity notice).
//!
//! Configured with `SMTP_URL` (e.g. `smtps://user:pass@smtp.example.org`) and
//! `MAIL_FROM`. Without them, the link is written to the server log, which is
//! convenient in development and must not be used in production.

use super::AppState;
use lettre::message::{header::ContentType, Mailbox};
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};

pub async fn send_reset(state: &AppState, to: &str, link: &str) {
    if state.settings.smtp.is_none() {
        tracing::warn!(%to, %link, "SMTP not configured: password reset link not sent");
        return;
    }
    let body = format!(
        "Bonjour,\n\nPour choisir un nouveau mot de passe Score It, ouvrez ce lien \
         (valable une heure) :\n\n{link}\n\nSi vous n'êtes pas à l'origine de cette \
         demande, ignorez ce message : votre mot de passe ne change pas.\n"
    );
    if let Err(e) = send(
        state,
        to,
        "Score It — réinitialisation du mot de passe",
        body,
    )
    .await
    {
        tracing::error!(error = %e, "could not send the password reset e-mail");
    }
}

/// Sends a plain-text e-mail. Fails when SMTP is not configured.
pub async fn send(
    state: &AppState,
    to: &str,
    subject: &str,
    body: String,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let smtp = state.settings.smtp.as_ref().ok_or("SMTP not configured")?;
    let from: Mailbox = smtp.from.parse()?;
    let to: Mailbox = to.parse()?;
    let message = Message::builder()
        .from(from)
        .to(to)
        .subject(subject)
        .header(ContentType::TEXT_PLAIN)
        .body(body)?;
    let transport = AsyncSmtpTransport::<Tokio1Executor>::from_url(&smtp.url)?.build();
    transport.send(message).await?;
    Ok(())
}
