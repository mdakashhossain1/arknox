use loco_rs::prelude::*;

use crate::{exchange_rates, settings::Settings};

pub struct ExchangeRates;

#[async_trait]
impl Task for ExchangeRates {
    fn task(&self) -> TaskInfo {
        TaskInfo {
            name: "exchange_rates".to_owned(),
            detail: "Fetch today's exchange rates. billing_autopay does this first anyway."
                .to_owned(),
        }
    }

    async fn run(&self, ctx: &AppContext, _vars: &task::Vars) -> Result<()> {
        let Some(url) = Settings::load(&ctx.config)?.exchange_rate_url else {
            return Err(Error::Message(
                "settings.exchange_rate_url (EXCHANGE_RATE_URL) is empty".to_owned(),
            ));
        };
        let kept = exchange_rates::refresh(&ctx.db, &url).await?;
        tracing::info!(
            stored = kept.stored,
            held = kept.held,
            "exchange rates refreshed"
        );
        Ok(())
    }
}
