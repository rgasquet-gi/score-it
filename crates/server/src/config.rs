// SPDX-License-Identifier: Apache-2.0
//! Configuration read from environment variables.

use app::backend::{Settings, SmtpSettings};
use app::model::Legal;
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
    pub legal: Legal,
    pub legal_dir: PathBuf,
}

fn var(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.trim().is_empty())
}

fn number<T: std::str::FromStr>(name: &str, default: T) -> Result<T, String> {
    var(name).map_or(Ok(default), |v| {
        v.trim()
            .parse()
            .map_err(|_| format!("{name}: expected a number, got `{v}`"))
    })
}

/// Publisher, host and privacy settings (LEGAL_*, PRIVACY_*).
fn legal_from_env(public_url: &str, mail_enabled: bool) -> Result<Legal, String> {
    let publisher_is_company = match var("LEGAL_PUBLISHER_KIND")
        .as_deref()
        .map(str::to_lowercase)
        .as_deref()
    {
        None | Some("individual" | "particulier") => false,
        Some("company" | "societe" | "société" | "association" | "organisation") => true,
        Some(other) => {
            return Err(format!(
                "LEGAL_PUBLISHER_KIND: expected `individual` or `company`, got `{other}`"
            ))
        }
    };
    // Multi-line addresses are easier to write with `\n` in env files.
    let text = |name: &str| var(name).map(|v| v.replace("\\n", "\n").trim().to_string());
    Ok(Legal {
        site_url: public_url.to_string(),
        publisher_is_company,
        publisher_name: text("LEGAL_PUBLISHER_NAME"),
        publisher_address: text("LEGAL_PUBLISHER_ADDRESS"),
        publisher_email: text("LEGAL_PUBLISHER_EMAIL"),
        publisher_phone: text("LEGAL_PUBLISHER_PHONE"),
        company_form: text("LEGAL_COMPANY_FORM"),
        company_registration: text("LEGAL_COMPANY_REGISTRATION"),
        company_vat: text("LEGAL_COMPANY_VAT"),
        director: text("LEGAL_DIRECTOR"),
        host_name: text("LEGAL_HOST_NAME"),
        host_address: text("LEGAL_HOST_ADDRESS"),
        host_phone: text("LEGAL_HOST_PHONE"),
        data_location: text("LEGAL_DATA_LOCATION"),
        privacy_email: text("PRIVACY_CONTACT_EMAIL"),
        dpo: text("PRIVACY_DPO"),
        last_updated: text("LEGAL_LAST_UPDATED"),
        min_age: number("LEGAL_MIN_AGE", 15)?,
        retention_days: number("ACCOUNT_RETENTION_DAYS", 1095)?,
        mail_enabled,
    })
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
            legal: legal_from_env(&public_url, smtp.is_some())?,
            legal_dir: var("LEGAL_DIR").unwrap_or_else(|| "legal".into()).into(),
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
            legal: self.legal.clone(),
            legal_dir: self.legal_dir.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{encode, legal_from_env};

    #[test]
    fn encodes_url_components() {
        assert_eq!(encode("p@ss:w/rd?#"), "p%40ss%3Aw%2Frd%3F%23");
        assert_eq!(encode("plain-Name_1.~"), "plain-Name_1.~");
    }

    #[test]
    fn reads_legal_settings() {
        // Only this test sets LEGAL_* variables.
        std::env::set_var("LEGAL_PUBLISHER_KIND", "company");
        std::env::set_var("LEGAL_HOST_ADDRESS", "1 rue X\\n75000 Paris");
        std::env::set_var("ACCOUNT_RETENTION_DAYS", "730");
        let l = legal_from_env("https://s.example", true).unwrap();
        assert!(l.publisher_is_company);
        assert_eq!(l.host_address.as_deref(), Some("1 rue X\n75000 Paris"));
        assert_eq!(l.retention_days, 730);
        assert_eq!(l.min_age, 15);
        assert!(l.missing().contains(&"LEGAL_COMPANY_REGISTRATION"));
        std::env::set_var("LEGAL_PUBLISHER_KIND", "nobody");
        assert!(legal_from_env("", false).is_err());
        for v in [
            "LEGAL_PUBLISHER_KIND",
            "LEGAL_HOST_ADDRESS",
            "ACCOUNT_RETENTION_DAYS",
        ] {
            std::env::remove_var(v);
        }
    }
}
