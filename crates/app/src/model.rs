// SPDX-License-Identifier: Apache-2.0
//! Data exchanged between the server and the browser.

use score_core::{GameDef, RoundEntry, Standing};
use serde::{Deserialize, Serialize};
use time::{Date, OffsetDateTime};
use uuid::Uuid;

/// The signed-in user.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Me {
    pub id: Uuid,
    pub email: String,
    pub display_name: String,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub birth_date: Option<Date>,
    pub avatar: String,
    pub is_public: bool,
    pub is_admin: bool,
    pub rating: i32,
}

/// Another player, as others see them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlayerCard {
    pub id: Uuid,
    pub display_name: String,
    pub avatar: String,
    pub rating: i32,
}

/// A game in the catalog list.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GameCard {
    pub slug: String,
    pub name: String,
    pub category: Option<String>,
    pub min_players: u8,
    pub max_players: u8,
    pub lowest_wins: bool,
    pub cooperative: bool,
    pub favorite: bool,
    pub owned: bool,
}

/// A seat chosen when starting a game: a user or a guest.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SeatInput {
    pub user_id: Option<Uuid>,
    pub guest_name: Option<String>,
    pub team: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SeatView {
    pub seat: u8,
    pub name: String,
    pub user_id: Option<Uuid>,
    pub avatar: Option<String>,
    pub team: Option<u8>,
    pub rating_delta: Option<i32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MatchStatus {
    Playing,
    Finished,
    Abandoned,
}

impl MatchStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            MatchStatus::Playing => "playing",
            MatchStatus::Finished => "finished",
            MatchStatus::Abandoned => "abandoned",
        }
    }

    pub fn parse(s: &str) -> MatchStatus {
        match s {
            "finished" => MatchStatus::Finished,
            "abandoned" => MatchStatus::Abandoned,
            _ => MatchStatus::Playing,
        }
    }
}

/// Everything needed to display or continue a game.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MatchView {
    pub id: Uuid,
    pub game: GameDef,
    pub seats: Vec<SeatView>,
    pub rounds: Vec<RoundEntry>,
    pub standing: Standing,
    pub status: MatchStatus,
    pub can_edit: bool,
    #[serde(with = "time::serde::rfc3339")]
    pub started_at: OffsetDateTime,
}

/// A line of the game history.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MatchSummary {
    pub id: Uuid,
    pub game_slug: String,
    pub game_name: String,
    pub status: MatchStatus,
    #[serde(with = "time::serde::rfc3339")]
    pub started_at: OffsetDateTime,
    pub players: Vec<String>,
    pub winners: Vec<String>,
    pub my_rank: Option<i32>,
}

/// "dd/mm/yyyy", as French readers expect.
pub fn format_date(d: Date) -> String {
    format!("{:02}/{:02}/{}", d.day(), u8::from(d.month()), d.year())
}

/// Parses "yyyy-mm-dd" (an HTML date input).
pub fn parse_date(s: &str) -> Option<Date> {
    Date::parse(s, time::macros::format_description!("[year]-[month]-[day]")).ok()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LeaderboardRow {
    pub rank: u32,
    pub player: PlayerCard,
    pub games_played: i32,
    pub wins: i32,
    pub is_me: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FriendRequest {
    pub from: PlayerCard,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Friends {
    pub friends: Vec<PlayerCard>,
    pub incoming: Vec<PlayerCard>,
    pub outgoing: Vec<PlayerCard>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BadgeView {
    pub id: String,
    pub label: String,
    pub description: String,
    pub earned: bool,
    /// Progress towards the badge, e.g. (37, 100).
    pub progress: (i64, i64),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GameStat {
    pub game_slug: String,
    pub game_name: String,
    pub played: i64,
    pub wins: i64,
    pub rating: Option<i32>,
}

/// The "year in review", similar to a music service's yearly recap.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Recap {
    pub year: i32,
    pub games_played: i64,
    pub wins: i64,
    pub distinct_games: i64,
    pub favourite_game: Option<String>,
    pub top_partner: Option<String>,
    pub best_streak: i64,
    pub rating_change: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AdminStats {
    pub users: i64,
    pub users_last_30_days: i64,
    pub matches: i64,
    pub matches_last_30_days: i64,
    pub top_games: Vec<(String, i64)>,
    pub missing_games: Vec<(String, i64)>,
    pub catalog_errors: Vec<String>,
}

/// Avatars users can pick (illustrations bundled with the app).
pub const AVATARS: &[&str] = &[
    "dice", "meeple", "pawn", "card", "crown", "star", "rocket", "cat",
];

/// Information about the instance, shown in the interface.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AppInfo {
    /// The official brand assets are available under /branding.
    pub branding: bool,
    pub version: String,
    /// Minimum age declared at sign-up; 0 for none.
    pub min_age: u8,
}

/// Who runs the instance, as required by French law (LCEN art. 6-III) and
/// the GDPR (art. 13). Everything comes from the operator's configuration.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Legal {
    /// Public address of the instance.
    pub site_url: String,
    /// A company (shows its registration details) rather than an individual.
    pub publisher_is_company: bool,
    pub publisher_name: Option<String>,
    pub publisher_address: Option<String>,
    pub publisher_email: Option<String>,
    pub publisher_phone: Option<String>,
    /// Legal form and share capital, e.g. "SAS au capital de 1 000 €".
    pub company_form: Option<String>,
    /// SIREN / RCS registration.
    pub company_registration: Option<String>,
    pub company_vat: Option<String>,
    /// Director of publication.
    pub director: Option<String>,
    pub host_name: Option<String>,
    pub host_address: Option<String>,
    pub host_phone: Option<String>,
    /// Where the data is stored, e.g. "en France" or "dans l'Union européenne".
    pub data_location: Option<String>,
    /// Where users exercise their GDPR rights.
    pub privacy_email: Option<String>,
    /// Data protection officer, if any.
    pub dpo: Option<String>,
    /// Date shown as "last updated" on the legal pages.
    pub last_updated: Option<String>,
    pub min_age: u8,
    /// Inactive accounts are deleted after this many days; 0 keeps them.
    pub retention_days: u32,
    /// Password reset and inactivity e-mails can be sent.
    pub mail_enabled: bool,
}

impl Legal {
    /// Required settings that are missing, by variable name.
    pub fn missing(&self) -> Vec<&'static str> {
        let mut missing = Vec::new();
        let mut need = |ok: bool, name: &'static str| {
            if !ok {
                missing.push(name);
            }
        };
        need(self.privacy_email.is_some(), "PRIVACY_CONTACT_EMAIL");
        need(self.host_name.is_some(), "LEGAL_HOST_NAME");
        need(self.host_address.is_some(), "LEGAL_HOST_ADDRESS");
        need(self.host_phone.is_some(), "LEGAL_HOST_PHONE");
        // An individual may stay anonymous (LCEN art. 6-III-2) as long as
        // the host knows them; a company must identify itself.
        if self.publisher_is_company {
            need(self.publisher_name.is_some(), "LEGAL_PUBLISHER_NAME");
            need(self.publisher_address.is_some(), "LEGAL_PUBLISHER_ADDRESS");
            need(self.publisher_email.is_some(), "LEGAL_PUBLISHER_EMAIL");
            need(self.company_form.is_some(), "LEGAL_COMPANY_FORM");
            need(
                self.company_registration.is_some(),
                "LEGAL_COMPANY_REGISTRATION",
            );
            need(self.director.is_some(), "LEGAL_DIRECTOR");
        }
        missing
    }
}

/// The legal pages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LegalPageKind {
    Notice,
    Privacy,
    Terms,
}

impl LegalPageKind {
    /// Name of the Markdown file that replaces the built-in text.
    pub fn file_name(self) -> &'static str {
        match self {
            LegalPageKind::Notice => "mentions-legales.md",
            LegalPageKind::Privacy => "confidentialite.md",
            LegalPageKind::Terms => "cgu.md",
        }
    }
}

/// A legal page: the operator's settings, and their own text if they wrote one.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LegalPage {
    pub legal: Legal,
    /// HTML rendered from the operator's Markdown file (raw HTML escaped).
    pub custom_html: Option<String>,
}
