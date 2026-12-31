use chrono::Utc;
use sea_orm::{prelude::DateTimeWithTimeZone, ActiveValue::Set};

pub use super::_entities::platform_settings::{ActiveModel, Column, Entity, Model};

impl sea_orm::ActiveModelBehavior for ActiveModel {}

/// What the stored Turnstile secret is encrypted for; it opens with nothing else.
pub const BOT_CHECK_SECRET_CONTEXT: &str = "platform_settings:bot_check_secret";

/// What the stored Google client secret is encrypted for.
pub const GOOGLE_SECRET_CONTEXT: &str = "platform_settings:google_client_secret";

/// One sign-in provider's settings as stored.
pub struct OauthSetting<'a> {
    pub on: bool,
    pub client_id: &'a str,
    pub sealed_secret: Option<&'a [u8]>,
    pub secret_updated_at: Option<DateTimeWithTimeZone>,
}

impl Model {
    /// The settings of the provider named by `slug` (`google`, `github`, `claude`, `chatgpt`).
    #[must_use]
    pub fn oauth(&self, slug: &str) -> OauthSetting<'_> {
        let (on, client_id, secret, updated) = match slug {
            "github" => (
                self.github_on,
                &self.github_client_id,
                &self.github_client_secret,
                self.github_client_secret_updated_at,
            ),
            "claude" => (
                self.claude_on,
                &self.claude_client_id,
                &self.claude_client_secret,
                self.claude_client_secret_updated_at,
            ),
            "chatgpt" => (
                self.chatgpt_on,
                &self.chatgpt_client_id,
                &self.chatgpt_client_secret,
                self.chatgpt_client_secret_updated_at,
            ),
            _ => (
                self.google_on,
                &self.google_client_id,
                &self.google_client_secret,
                self.google_client_secret_updated_at,
            ),
        };
        OauthSetting {
            on,
            client_id,
            sealed_secret: secret.as_deref(),
            secret_updated_at: updated,
        }
    }
}

/// What a provider's stored client secret is encrypted for.
#[must_use]
pub fn oauth_secret_context(slug: &str) -> String {
    format!("platform_settings:{slug}_client_secret")
}

impl ActiveModel {
    /// Stores the settings of the provider named by `slug`; a new sealed secret replaces the
    /// stored one, `None` leaves it.
    pub fn set_oauth(
        &mut self,
        slug: &str,
        on: bool,
        client_id: String,
        new_sealed_secret: Option<Vec<u8>>,
    ) {
        let now = Some(Utc::now().into());
        match slug {
            "github" => {
                self.github_on = Set(on);
                self.github_client_id = Set(client_id);
                if let Some(sealed) = new_sealed_secret {
                    self.github_client_secret = Set(Some(sealed));
                    self.github_client_secret_updated_at = Set(now);
                }
            }
            "claude" => {
                self.claude_on = Set(on);
                self.claude_client_id = Set(client_id);
                if let Some(sealed) = new_sealed_secret {
                    self.claude_client_secret = Set(Some(sealed));
                    self.claude_client_secret_updated_at = Set(now);
                }
            }
            "chatgpt" => {
                self.chatgpt_on = Set(on);
                self.chatgpt_client_id = Set(client_id);
                if let Some(sealed) = new_sealed_secret {
                    self.chatgpt_client_secret = Set(Some(sealed));
                    self.chatgpt_client_secret_updated_at = Set(now);
                }
            }
            _ => {
                self.google_on = Set(on);
                self.google_client_id = Set(client_id);
                if let Some(sealed) = new_sealed_secret {
                    self.google_client_secret = Set(Some(sealed));
                    self.google_client_secret_updated_at = Set(now);
                }
            }
        }
    }
}
