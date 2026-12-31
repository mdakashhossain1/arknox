#![allow(non_upper_case_globals)]
use chrono::{DateTime, Utc};
use loco_rs::prelude::*;
use serde_json::json;

use crate::{email::Purpose, models::contact_messages, settings::Settings};

static notice: Dir<'_> = include_dir!("src/mailers/contact/notice");

pub struct ContactMailer {}

impl ContactMailer {
    /// Tells the support address about one stored message.
    ///
    /// # Errors
    ///
    /// When the mail cannot be sent.
    pub async fn send_notice(
        ctx: &AppContext,
        to: &str,
        message: &contact_messages::Model,
        received: DateTime<Utc>,
    ) -> Result<()> {
        let locals = json!({
            "name": message.name,
            "email": message.email,
            "phone": message.phone,
            "service": message.service,
            "message": message.message,
            "pid": message.pid,
            "received": received.format("%Y-%m-%d %H:%M").to_string(),
            "adminUrl": Settings::load(&ctx.config)?.admin_url,
        });
        crate::email::send(ctx, Purpose::General, &notice, to, locals)
            .await
            .map(drop)
    }
}
