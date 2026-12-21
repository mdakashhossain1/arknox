pub use super::_entities::platform_settings::{ActiveModel, Column, Entity, Model};

impl sea_orm::ActiveModelBehavior for ActiveModel {}

/// What the stored Turnstile secret is encrypted for; it opens with nothing else.
pub const BOT_CHECK_SECRET_CONTEXT: &str = "platform_settings:bot_check_secret";

/// What the stored Google client secret is encrypted for.
pub const GOOGLE_SECRET_CONTEXT: &str = "platform_settings:google_client_secret";
