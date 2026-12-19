use loco_rs::prelude::*;

pub struct BillingAutopay;

#[async_trait]
impl Task for BillingAutopay {
    fn task(&self) -> TaskInfo {
        TaskInfo {
            name: "billing_autopay".to_owned(),
            detail: "Fetch exchange rates, then pay due instalments from client balances. The \
                     daily job run does this; use the task to run it by hand."
                .to_owned(),
        }
    }

    async fn run(&self, ctx: &AppContext, _vars: &task::Vars) -> Result<()> {
        crate::billing::autopay(ctx).await
    }
}
