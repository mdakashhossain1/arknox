use std::collections::BTreeSet;

use loco_rs::prelude::*;
use sea_orm::TransactionTrait;

use crate::{
    billing::settle,
    models::{billing_settings, instalments},
};

pub struct BillingAutopay;

#[async_trait]
impl Task for BillingAutopay {
    fn task(&self) -> TaskInfo {
        TaskInfo {
            name: "billing_autopay".to_owned(),
            detail: "Pay due instalments from client balances. Run it once a day.".to_owned(),
        }
    }

    async fn run(&self, ctx: &AppContext, _vars: &task::Vars) -> Result<()> {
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
