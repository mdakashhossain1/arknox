//! A client's own identity proof: see it, start it, and follow it (`kyc-verification.md`).
use chrono::Utc;
use loco_rs::{auth::session::CurrentUser, prelude::*};
use sea_orm::QueryOrder;

use super::{admin::path_pid, organizations::manageable_logged};
use crate::{
    dtos::kyc::{documents, OwnCheckInput, ProofResponse, StartInput, StatusResponse},
    initializers::rate_limit::ClientAddress,
    kyc::{
        service::{self, Start, Verification},
        Check, CheckInput, CONSENT_VERSION,
    },
    models::{_entities::kyc_verifications, users},
    secrets::Keyring,
    staff_access::{self, not_found},
};

const POLL_QUIET_SECONDS: i64 = 3;
const HISTORY_LIMIT: u64 = 20;

fn proof(keys: &Keyring, row: &Verification) -> ProofResponse {
    let name = (row.status == "verified")
        .then(|| service::answer(keys, row))
        .flatten()
        .and_then(|result| {
            result
                .pointer("/user/name")
                .or_else(|| result.pointer("/documents/AADHAAR/name"))
                .and_then(|name| name.as_str().map(str::to_owned))
        });
    ProofResponse {
        pid: row.pid.to_string(),
        status: row.status.clone(),
        documents: documents(row),
        error_code: row.error_code.clone().filter(|_| row.status == "failed"),
        name,
        masked_id: row.subject_masked.clone(),
        authorize_url: service::link(keys, row),
        session_expires_at: row.session_expires_at.map(|at| at.with_timezone(&Utc)),
        verified_at: row.verified_at.map(|at| at.with_timezone(&Utc)),
        valid_until: row.valid_until.map(|at| at.with_timezone(&Utc)),
    }
}

/// The proof the person holds, else their newest check, read once at the provider while it
/// still waits.
#[debug_handler]
async fn status(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    manageable_logged(&ctx, path_pid(&pid)?, &user).await?;
    let available = service::is_available(&service::settings(&ctx.db).await?);
    let mut shown = match service::current_proof(&ctx.db, user.id).await? {
        Some(held) => Some(held),
        None => service::latest(&ctx.db, user.id).await?,
    };
    if let (true, Some(row)) = (available, shown.as_ref()) {
        let quiet = row.checked_at.is_some_and(|at| {
            (Utc::now() - at.with_timezone(&Utc)).num_seconds() < POLL_QUIET_SECONDS
        });
        if row.status == "pending" && !quiet {
            let keys = staff_access::keys(&ctx)?;
            match service::poll(&ctx, &keys, row.clone()).await {
                Ok(settled) => shown = Some(settled),
                Err(err) => tracing::warn!(error = %err, "a verification could not be read"),
            }
        }
    }
    let keys = staff_access::keys(&ctx)?;
    format::json(StatusResponse {
        available,
        consent_version: CONSENT_VERSION.to_owned(),
        proof: shown.as_ref().map(|row| proof(&keys, row)),
    })
}

#[debug_handler]
async fn history(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    manageable_logged(&ctx, path_pid(&pid)?, &user).await?;
    let keys = staff_access::keys(&ctx)?;
    let rows = kyc_verifications::Entity::find()
        .filter(kyc_verifications::Column::UserId.eq(user.id))
        .order_by_desc(kyc_verifications::Column::CreatedAt)
        .limit(HISTORY_LIMIT)
        .all(&ctx.db)
        .await?;
    format::json(rows.iter().map(|row| proof(&keys, row)).collect::<Vec<_>>())
}

#[debug_handler]
async fn begin(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    ClientAddress(ip): ClientAddress,
    Path(pid): Path<String>,
    Json(input): Json<StartInput>,
) -> Result<Response> {
    let (organization, _) = manageable_logged(&ctx, path_pid(&pid)?, &user).await?;
    if organization.is_suspended() {
        return Err(not_found());
    }
    let keys = staff_access::keys(&ctx)?;
    let row = service::start(
        &ctx,
        &keys,
        Start {
            user: &user,
            organization_id: organization.id,
            consent_version: &input.consent_version,
            ip: ip.as_deref(),
        },
    )
    .await?;
    format::json(proof(&keys, &row))
}

/// Checks the person's own PAN, GST number, passport, driving licence or voter id.
#[debug_handler]
async fn own_check(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    ClientAddress(ip): ClientAddress,
    Path(pid): Path<String>,
    Json(input): Json<OwnCheckInput>,
) -> Result<Response> {
    let (organization, _) = manageable_logged(&ctx, path_pid(&pid)?, &user).await?;
    if organization.is_suspended() {
        return Err(not_found());
    }
    if !["gst", "pan", "passport", "driving_licence", "voter_id"].contains(&input.kind.as_str()) {
        return Err(not_found());
    }
    let details = CheckInput {
        number: input.number,
        name: input.name,
        dob: input.dob,
    };
    let check = Check::parse(&input.kind, &details)
        .map_err(|_| crate::billing::invalid("kyc_invalid_input"))?;
    let keys = staff_access::keys(&ctx)?;
    let row = service::run_own_check(
        &ctx,
        &keys,
        Start {
            user: &user,
            organization_id: organization.id,
            consent_version: &input.consent_version,
            ip: ip.as_deref(),
        },
        &check,
    )
    .await?;
    format::json(proof(&keys, &row))
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/organizations")
        .add("/{pid}/kyc", get(status))
        .add("/{pid}/kyc/history", get(history))
}

pub fn guarded_routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/organizations")
        .add("/{pid}/kyc/start", post(begin))
        .add("/{pid}/kyc/check", post(own_check))
}
