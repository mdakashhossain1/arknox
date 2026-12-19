//! Delivers outbox jobs through Loco's queue, in development and tests.

use std::time::Duration;

use loco_rs::prelude::*;
use serde::{Deserialize, Serialize};

use crate::jobs::{self, MAX_ATTEMPTS};

/// Only the job's pid travels through the queue.
#[derive(Debug, Deserialize, Serialize)]
pub struct JobArgs {
    pub job: Uuid,
}

pub struct JobWorker {
    ctx: AppContext,
}

#[async_trait]
impl BackgroundWorker<JobArgs> for JobWorker {
    fn build(ctx: &AppContext) -> Self {
        Self { ctx: ctx.clone() }
    }

    // A busy job is retried without using an attempt, so allow a few more.
    fn max_retries() -> u32 {
        MAX_ATTEMPTS.unsigned_abs() + 3
    }

    fn retry_backoff() -> Duration {
        Duration::from_secs(10)
    }

    async fn perform(&self, args: JobArgs) -> Result<()> {
        let outcome = jobs::run(&self.ctx, args.job).await?;
        if outcome.retry_later() {
            return Err(Error::Message(format!("job {outcome:?}, retry later")));
        }
        Ok(())
    }
}
