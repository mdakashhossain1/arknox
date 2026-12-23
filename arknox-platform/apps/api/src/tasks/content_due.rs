use loco_rs::prelude::*;

use crate::content::{self, SiteUpdate};

pub struct ContentDue;

#[async_trait]
impl Task for ContentDue {
    fn task(&self) -> TaskInfo {
        TaskInfo {
            name: "content_due".to_owned(),
            detail: "Ask the website to rebuild for scheduled blog posts whose time has come. \
                     Run it every few minutes."
                .to_owned(),
        }
    }

    async fn run(&self, ctx: &AppContext, _vars: &task::Vars) -> Result<()> {
        let (posts, update) = content::announce_due(ctx).await?;
        tracing::info!(posts, site = ?update, "scheduled posts checked");
        if update == SiteUpdate::Failed {
            return Err(Error::Message(
                "the website deploy hook failed; the posts are tried again next run".to_owned(),
            ));
        }
        Ok(())
    }
}
