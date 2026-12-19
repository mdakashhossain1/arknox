use std::collections::BTreeSet;

use loco_rs::prelude::*;
use sea_orm::TransactionTrait;

use crate::{
    billing::settle,
    exchange_rates,
    models::{billing_settings, instalments},
    settings::Settings,
};

pub struct BillingAutopay;

#[async_trait]
impl Task for BillingAutopay {
    fn task(&self) -> TaskInfo {
        TaskInfo {
            name: "billing_autopay".to_owned(),
            detail: "Fetch exchange rates, then pay due instalments from client balances. \
                     Run it once a day."
                .to_owned(),
        }
    }

    async fn run(&self, ctx: &AppContext, _vars: &task::Vars) -> Result<()> {
        // Before any lock is taken. Without a fresh rate converted bills are only skipped,
        // so a failed fetch must not stop the rest.
        if let Some(url) = Settings::load(&ctx.config)?.exchange_rate_url {
            if let Err(err) = exchange_rates::refresh(&ctx.db, &url).await {
                tracing::warn!(error = %err, "exchange rates were not refreshed");
            }
        }
        let today = billing_settings::Model::today(&ctx.db).await?;
        let organizations: BTreeSet<i64> = instalments::Model::due(&ctx.db, None, today)
            .await?
            .into_iter()
            .map(|due| due.organization_id)
            .collect();
        // One transaction each, so one that fails does not hold back the others.
        let mut failed = 0;
        for organization_id in organizations {
            let paid = async {
                let txn = ctx.db.begin().await?;
                settle(&txn, organization_id).await?;
                txn.commit().await?;
                Ok::<_, Error>(())
            };
            if let Err(err) = paid.await {
                tracing::error!(error = %err, "auto-pay failed for one organization");
                failed += 1;
            }
        }
        if failed == 0 {
            Ok(())
        } else {
            Err(Error::Message(format!(
                "auto-pay failed for {failed} organization(s)"
            )))
        }
    }
}
