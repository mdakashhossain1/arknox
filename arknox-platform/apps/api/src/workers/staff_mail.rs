//! Staff mail jobs. Their arguments name the person only, so no secret waits in the
//! queue; a link is issued when its mail is written.

use chrono::{DateTime, Utc};
use loco_rs::prelude::*;
use sea_orm::TransactionTrait;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{mailers::staff::StaffMailer, models::staff};

#[derive(Debug, Deserialize, Serialize)]
pub struct StaffLinkArgs {
    pub staff: Uuid,
}

pub struct StaffLinkWorker {
    ctx: AppContext,
}

#[async_trait]
impl BackgroundWorker<StaffLinkArgs> for StaffLinkWorker {
    fn build(ctx: &AppContext) -> Self {
        Self { ctx: ctx.clone() }
    }

    async fn perform(&self, args: StaffLinkArgs) -> Result<()> {
        let txn = self.ctx.db.begin().await?;
        let waiting = staff::Model::lock_by_pid(&txn, args.staff)
            .await?
            .filter(|person| person.disabled_at.is_none() && person.password_hash.is_none());
        let Some(person) = waiting else {
            return Ok(());
        };
        let token = person.issue_link(&txn).await?;
        txn.commit().await?;
        StaffMailer::send_link(&self.ctx, &person.email, &token).await
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub struct CodeLockArgs {
    pub staff: Uuid,
    pub until: DateTime<Utc>,
}

pub struct CodeLockWorker {
    ctx: AppContext,
}

#[async_trait]
impl BackgroundWorker<CodeLockArgs> for CodeLockWorker {
    fn build(ctx: &AppContext) -> Self {
        Self { ctx: ctx.clone() }
    }

    async fn perform(&self, args: CodeLockArgs) -> Result<()> {
        match staff::Model::find_by_pid(&self.ctx.db, args.staff).await? {
            Some(person) => {
                StaffMailer::send_code_locked(&self.ctx, &person.email, args.until).await
            }
            None => Ok(()),
        }
    }
}
