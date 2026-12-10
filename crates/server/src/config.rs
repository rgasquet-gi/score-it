// SPDX-License-Identifier: Apache-2.0
//! Configuration read from environment variables.

use app::backend::{Settings, SmtpSettings};
use std::path::PathBuf;

pub struct Config {
    pub database_url: String,
    pub db_max_connections: u32,
    pub games_dir: PathBuf,
    pub branding_dir: PathBuf,
    pub public_url: String,
    pub secure_cookies: bool,
    pub trust_proxy: bool,
    pub smtp: Option<SmtpSettings>,
}

fn var(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.trim().is_empty())
}

fn flag(name: &str, default: bool) -> Result<bool, String> {
    match var(name).as_deref().map(str::to_lowercase).as_deref() {
        None => Ok(default),
        Some("1" | "true" | "yes" | "on") => Ok(true),
        Some("0" | "false" | "no" | "off") => Ok(false),
        Some(other) => Err(format!("{name}: expected true or false, got `{other}`")),
    }
}

/// Reads a secret from `NAME`, or from the file named by `NAME_FILE`
/// (Podman and Kubernetes secrets are mounted as files).
fn secret(name: &str) -> Result<Option<String>, String> {
    if let Some(path) = var(&format!("{name}_FILE")) {
        return std::fs::read_to_string(&path)
            .map(|s| Some(s.trim().to_string()))
            .map_err(|e| format!("{name}_FILE ({path}): {e}"));
    }
    Ok(var(name))
}

impl Config {
    pub fn from_env() -> Result<Config, String> {
        let database_url = secret("DATABASE_URL")?.ok_or("DATABASE_URL is required")?;
        let public_url = var("PUBLIC_URL")
            .unwrap_or_else(|| "http://localhost:3000".into())
            .trim_end_matches('/')
            .to_string();
        let secure_default = public_url.starts_with("https://");
        let smtp = match (secret("SMTP_URL")?, var("MAIL_FROM")) {
            (Some(url), Some(from)) => Some(SmtpSettings { url, from }),
            (Some(_), None) => return Err("SMTP_URL is set but MAIL_FROM is missing".into()),
            _ => None,
        };
        Ok(Config {
            database_url,
            db_max_connections: var("DATABASE_MAX_CONNECTIONS")
                .map(|v| {
                    v.parse()
                        .map_err(|_| "DATABASE_MAX_CONNECTIONS must be a number")
                })
                .transpose()?
                .unwrap_or(10),
            games_dir: var("GAMES_DIR").unwrap_or_else(|| "games".into()).into(),
            branding_dir: var("BRANDING_DIR")
                .unwrap_or_else(|| "branding".into())
                .into(),
            secure_cookies: flag("SECURE_COOKIES", secure_default)?,
            trust_proxy: flag("TRUST_PROXY", false)?,
            public_url,
            smtp,
        })
    }

    pub fn settings(&self) -> Settings {
        Settings {
            secure_cookies: self.secure_cookies,
            branding: self.branding_dir.join("logo.png").is_file(),
            public_url: self.public_url.clone(),
            trust_proxy: self.trust_proxy,
            smtp: self.smtp.clone(),
        }
    }
}
