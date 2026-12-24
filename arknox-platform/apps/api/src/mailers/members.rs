//! Mail about who belongs to an organization: an invitation to join, in the language of the
//! person who invites, and the code that makes another owner.
#![allow(non_upper_case_globals)]

use loco_rs::prelude::*;
use serde_json::{json, Value};

use crate::{
    email::Purpose,
    identity::unlinked,
    models::{
        account_codes::CODE_MINUTES, organization_invitations::INVITATION_DAYS, organizations::Role,
    },
    pdf::labels::Language,
    settings::Settings,
};

static invitation_en: Dir<'_> = include_dir!("src/mailers/members/invitation/en");
static invitation_hi: Dir<'_> = include_dir!("src/mailers/members/invitation/hi");
static invitation_ar: Dir<'_> = include_dir!("src/mailers/members/invitation/ar");
static owner_code_en: Dir<'_> = include_dir!("src/mailers/members/owner_code/en");
static owner_code_hi: Dir<'_> = include_dir!("src/mailers/members/owner_code/hi");
static owner_code_ar: Dir<'_> = include_dir!("src/mailers/members/owner_code/ar");

const fn invitation(language: Language) -> &'static Dir<'static> {
    match language {
        Language::En => &invitation_en,
        Language::Hi => &invitation_hi,
        Language::Ar => &invitation_ar,
    }
}

const fn owner_code(language: Language) -> &'static Dir<'static> {
    match language {
        Language::En => &owner_code_en,
        Language::Hi => &owner_code_hi,
        Language::Ar => &owner_code_ar,
    }
}

pub struct MembersMailer;

/// What an invitation's mail says.
pub struct InvitationMail<'a> {
    pub organization: &'a str,
    pub inviter: &'a str,
    /// The inviter's checked address, which a made-up name cannot replace.
    pub inviter_email: &'a str,
    pub role: Role,
    pub token: &'a str,
}

impl MembersMailer {
    /// The link that joins an organization. It reaches people who did not ask for it, so the
    /// names go in [`unlinked`].
    ///
    /// # Errors
    ///
    /// When the mail cannot be sent.
    pub async fn send_invitation(
        ctx: &AppContext,
        email: &str,
        mail: &InvitationMail<'_>,
        language: Language,
    ) -> Result<()> {
        let locals = json!({
            "organization": unlinked(mail.organization),
            "inviter": unlinked(mail.inviter),
            "inviterEmail": mail.inviter_email,
            "admin": mail.role == Role::Admin,
            "token": mail.token,
            "days": INVITATION_DAYS,
            "panelUrl": Settings::load(&ctx.config)?.panel_url,
        });
        Self::send(ctx, invitation(language), email, locals).await
    }

    /// The code an owner enters to make another person an owner.
    ///
    /// # Errors
    ///
    /// When the mail cannot be sent.
    pub async fn send_owner_code(
        ctx: &AppContext,
        email: &str,
        name: &str,
        person: &str,
        organization: &str,
        code: &str,
        language: Language,
    ) -> Result<()> {
        let locals = json!({
            "name": name,
            "person": person,
            "organization": organization,
            "code": code,
            "minutes": CODE_MINUTES,
        });
        Self::send(ctx, owner_code(language), email, locals).await
    }

    async fn send(ctx: &AppContext, template: &Dir<'_>, email: &str, locals: Value) -> Result<()> {
        crate::email::send(ctx, Purpose::Account, template, email, locals)
            .await
            .map(drop)
    }
}
