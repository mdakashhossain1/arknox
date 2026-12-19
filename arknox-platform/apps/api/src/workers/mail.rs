//! Queued mail that goes from the sender chosen for its purpose.

use loco_rs::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{email::Purpose, mailers::auth::AuthMailer};

#[derive(Debug, Deserialize, Serialize)]
pub struct MailArgs {
    pub purpose: String,
    /// A template name that [`template`] knows.
    pub template: String,
    pub to: String,
    pub locals: Value,
}

pub struct MailWorker {
    ctx: AppContext,
}

#[async_trait]
impl BackgroundWorker<MailArgs> for MailWorker {
    fn build(ctx: &AppContext) -> Self {
        Self { ctx: ctx.clone() }
    }

    async fn perform(&self, args: MailArgs) -> Result<()> {
        let purpose = Purpose::parse(&args.purpose)
            .ok_or_else(|| Error::Message(format!("unknown mail purpose {}", args.purpose)))?;
        let template = AuthMailer::template(&args.template)
            .ok_or_else(|| Error::Message(format!("unknown mail template {}", args.template)))?;
        crate::email::send(&self.ctx, purpose, template, &args.to, args.locals)
            .await
            .map(drop)
    }
}
