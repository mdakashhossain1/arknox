use loco_rs::prelude::*;

use crate::jobs::{self, Schedule};

pub struct Jobs;

#[async_trait]
impl Task for Jobs {
    fn task(&self) -> TaskInfo {
        TaskInfo {
            name: "jobs".to_owned(),
            detail: "Background jobs. `schedule:daily`, `schedule:monthly` or `schedule:sweep` \
                     starts a timed run; `retry:<job pid>` sends a failed job again."
                .to_owned(),
        }
    }

    async fn run(&self, ctx: &AppContext, vars: &task::Vars) -> Result<()> {
        if let Ok(name) = vars.cli_arg("schedule") {
            let schedule = Schedule::parse(name).ok_or_else(|| {
                Error::Message("schedule must be daily, monthly or sweep".to_owned())
            })?;
            return jobs::run_schedule(ctx, schedule).await;
        }
        if let Ok(pid) = vars.cli_arg("retry") {
            let pid = Uuid::parse_str(pid)
                .map_err(|_| Error::Message("retry needs a job pid".to_owned()))?;
            return jobs::retry(ctx, pid).await.map_err(|err| match err {
                Error::NotFound => Error::Message("no failed job has that pid".to_owned()),
                other => other,
            });
        }
        Err(Error::Message(
            "give schedule:<daily|monthly|sweep> or retry:<job pid>".to_owned(),
        ))
    }
}
