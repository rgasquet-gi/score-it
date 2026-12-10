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

/// Percent-encodes a URL component (user name, password, database name).
fn encode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// Builds the connection URL from DB_HOST, DB_PORT, DB_USER, DB_PASSWORD
/// (or DB_PASSWORD_FILE), DB_NAME and DB_SSLMODE, so that the password can
/// live alone in a secret.
fn database_url_from_parts() -> Result<String, String> {
    let host = var("DB_HOST").ok_or("DATABASE_URL or DB_HOST is required")?;
    let port = var("DB_PORT").unwrap_or_else(|| "5432".into());
    let user = var("DB_USER").unwrap_or_else(|| "scoreit".into());
    let name = var("DB_NAME").unwrap_or_else(|| "scoreit".into());
    let password = secret("DB_PASSWORD")?.ok_or("DB_PASSWORD or DB_PASSWORD_FILE is required")?;
    let sslmode = var("DB_SSLMODE").unwrap_or_else(|| "prefer".into());
    Ok(format!(
        "postgres://{}:{}@{host}:{port}/{}?sslmode={}",
        encode(&user),
        encode(&password),
        encode(&name),
        encode(&sslmode)
    ))
}

impl Config {
    pub fn from_env() -> Result<Config, String> {
        let database_url = match secret("DATABASE_URL")? {
            Some(url) => url,
            None => database_url_from_parts()?,
        };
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

#[cfg(test)]
mod tests {
    use super::encode;

    #[test]
    fn encodes_url_components() {
        assert_eq!(encode("p@ss:w/rd?#"), "p%40ss%3Aw%2Frd%3F%23");
        assert_eq!(encode("plain-Name_1.~"), "plain-Name_1.~");
    }
}
