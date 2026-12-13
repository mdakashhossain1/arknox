use loco_rs::{auth::session_store, prelude::*};
use sea_orm::TransactionTrait;

use crate::{
    identity::normalize_email,
    models::{
        audit_logs::{self, StaffEvent},
        staff,
    },
    settings::Settings,
    staff_access::Role,
};

/// Creates the first Owner, or lets an Owner who is locked out start again.
///
/// Returns the one-time link. With a working Owner around only an existing Owner can
/// be reset, and only with `force`.
///
/// # Errors
///
/// When the address is invalid, the request is refused as above, or on a database error.
pub async fn prepare(ctx: &AppContext, email: &str, force: bool) -> Result<String> {
    let email = normalize_email(email);
    if !staff::is_email(&email) {
        return Err(Error::string("email is not a valid address"));
    }
    let settings = Settings::load(&ctx.config)?;
    let txn = ctx.db.begin().await?;
    let working = staff::Model::lock_working_owners(&txn).await?;
    let found = staff::Model::find_by_email(&txn, &email).await?;
    if !working.is_empty() {
        if !found
            .as_ref()
            .is_some_and(|person| person.role() == Some(Role::Owner))
        {
            return Err(Error::string(
                "there is an active Owner, so only an existing Owner can be reset",
            ));
        }
        if !force {
            return Err(Error::string(
                "there is an active Owner; add force:true to reset this Owner's sign-in",
            ));
        }
    }
    let (person, action) = match found {
        Some(person) => (
            person.restore_as_owner(&txn).await?,
            "staff_two_factor_reset",
        ),
        None => (
            staff::Model::invite(&txn, &email, Role::Owner).await?,
            "staff_invited",
        ),
    };
    person.reset_sign_in(&txn).await?;
    let token = person.issue_link(&txn).await?;
    let event = StaffEvent {
        action,
        target: Some(person.email.clone()),
        ..Default::default()
    };
    audit_logs::Model::record_staff(&txn, event).await?;
    txn.commit().await?;
    session_store::sign_out_everywhere(ctx, &person.pid.to_string()).await?;
    Ok(format!("{}/invite#{token}", settings.admin_url))
}

pub struct StaffOwner;

#[async_trait]
impl Task for StaffOwner {
    fn task(&self) -> TaskInfo {
        TaskInfo {
            name: "staff_owner".to_owned(),
            detail: "Create the first staff Owner or reset an Owner's sign-in, and print the \
                     one-time link.\nUsage:\ncargo run -- task staff_owner \
                     email:you@example.com [force:true]"
                .to_owned(),
        }
    }

    async fn run(&self, ctx: &AppContext, vars: &task::Vars) -> Result<()> {
        let email = vars
            .cli_arg("email")
            .map_err(|_| Error::string("email is mandatory"))?;
        let force = vars.cli_arg("force").is_ok_and(|value| value == "true");
        let link = prepare(ctx, email, force).await?;
        println!("Open this link within 24 hours; it works once:\n{link}");
        Ok(())
    }
}
