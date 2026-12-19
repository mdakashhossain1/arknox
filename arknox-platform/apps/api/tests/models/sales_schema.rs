use serial_test::serial;

use super::billing_support::{database, number, organization, rejects, run};

const ISSUED: &str = "an issued quotation version cannot be changed or deleted";

async fn quotation(db: &sea_orm::DatabaseConnection, numbered: bool) -> i64 {
    let organization = organization(db).await;
    let value = if numbered {
        "1000000 + floor(random() * 1000000000)::int"
    } else {
        "NULL"
    };
    number(
        db,
        &format!(
            "INSERT INTO quotations (organization_id, number) VALUES ({organization}, {value}) \
             RETURNING id"
        ),
    )
    .await
}

async fn file(db: &sea_orm::DatabaseConnection) -> i64 {
    number(
        db,
        &format!(
            "INSERT INTO files (kind, storage_key, name, content_type, size, sha256, by_pid, by_name) \
             VALUES ('quotation', 'files/{}', 'Q.pdf', 'application/pdf', 10, '{}', \
                     gen_random_uuid(), 'Riya') RETURNING id",
            uuid::Uuid::new_v4(),
            "a".repeat(64)
        ),
    )
    .await
}

fn version(quotation: i64, n: i32, issued: Option<i64>) -> String {
    let (snapshot, pdf, at) = issued.map_or_else(
        || ("NULL".to_owned(), "NULL".to_owned(), "NULL"),
        |file| ("'{}'::jsonb".to_owned(), file.to_string(), "now()"),
    );
    format!(
        "INSERT INTO quotation_versions \
         (quotation_id, n, currency, valid_until, tax_rate_bp, tax_kind, snapshot, pdf_file_id, \
          issued_at, by_pid, by_name) \
         VALUES ({quotation}, {n}, 'INR', current_date + 30, 1800, 'igst', {snapshot}, {pdf}, \
                 {at}, gen_random_uuid(), 'Riya') RETURNING id"
    )
}

#[tokio::test]
#[serial]
async fn an_issued_version_never_changes() {
    let db = database().await;
    let quotation = quotation(&db, true).await;
    let pdf = file(&db).await;
    let issued = number(&db, &version(quotation, 1, Some(pdf))).await;
    rejects(
        &db,
        &format!("UPDATE quotation_versions SET total = 5 WHERE id = {issued}"),
        ISSUED,
    )
    .await;
    rejects(
        &db,
        &format!("DELETE FROM quotation_versions WHERE id = {issued}"),
        ISSUED,
    )
    .await;
    rejects(
        &db,
        "TRUNCATE quotation_versions CASCADE",
        "cannot be truncated",
    )
    .await;

    let draft = number(&db, &version(quotation, 2, None)).await;
    run(
        &db,
        &format!("UPDATE quotation_versions SET total = 5 WHERE id = {draft}"),
    )
    .await;
    rejects(
        &db,
        &version(quotation, 3, None),
        "quotation_versions_one_draft",
    )
    .await;
    run(
        &db,
        &format!("DELETE FROM quotation_versions WHERE id = {draft}"),
    )
    .await;
    rejects(
        &db,
        &version(quotation, 4, Some(file(&db).await)).replace("'{}'::jsonb", "NULL"),
        "quotation_versions_issued",
    )
    .await;
}

#[tokio::test]
#[serial]
async fn numbers_and_acceptances_stay() {
    let db = database().await;
    let numbered = quotation(&db, true).await;
    rejects(
        &db,
        &format!("DELETE FROM quotations WHERE id = {numbered}"),
        "a numbered quotation cannot be deleted",
    )
    .await;
    rejects(
        &db,
        &format!("UPDATE quotations SET number = number + 1 WHERE id = {numbered}"),
        "a quotation number cannot change",
    )
    .await;

    let draft = quotation(&db, false).await;
    number(&db, &version(draft, 1, None)).await;
    run(&db, &format!("DELETE FROM quotations WHERE id = {draft}")).await;
    assert_eq!(
        number(
            &db,
            &format!("SELECT count(*) FROM quotation_versions WHERE quotation_id = {draft}")
        )
        .await,
        0
    );

    run(
        &db,
        &format!(
            "UPDATE quotations SET accepted_at = now(), accepted_on = current_date, \
             accepted_version = 1, accepted_via = 'staff', project_pid = gen_random_uuid() \
             WHERE id = {numbered}"
        ),
    )
    .await;
    rejects(
        &db,
        &format!("UPDATE quotations SET project_pid = gen_random_uuid() WHERE id = {numbered}"),
        "an acceptance cannot be changed",
    )
    .await;
    run(
        &db,
        &format!("UPDATE quotations SET view_count = view_count + 1 WHERE id = {numbered}"),
    )
    .await;
    let unnumbered = quotation(&db, false).await;
    rejects(
        &db,
        &format!(
            "UPDATE quotations SET accepted_at = now(), accepted_on = current_date, \
             accepted_version = 1, accepted_via = 'staff' WHERE id = {unnumbered}"
        ),
        "quotations_accepted_numbered",
    )
    .await;
}

#[tokio::test]
#[serial]
async fn single_rows_and_lead_rules_hold() {
    let db = database().await;
    rejects(&db, "DELETE FROM company_profile", "keeps exactly one row").await;
    rejects(&db, "DELETE FROM bank_account", "keeps exactly one row").await;
    rejects(
        &db,
        "INSERT INTO company_profile (id) VALUES (2)",
        "company_profile_single_row",
    )
    .await;
    rejects(
        &db,
        "UPDATE bank_account SET ifsc = 'sbin0001234'",
        "bank_account_ifsc_check",
    )
    .await;

    let lead = "INSERT INTO leads (title, contact_name, source";
    rejects(
        &db,
        &format!("{lead}, status) VALUES ('Site', 'Asha', 'website', 'lost')"),
        "leads_lost_reason",
    )
    .await;
    rejects(
        &db,
        &format!("{lead}, value) VALUES ('Site', 'Asha', 'website', 100)"),
        "leads_value_currency",
    )
    .await;
    rejects(
        &db,
        &format!("{lead}, tender_ref) VALUES ('Site', 'Asha', 'referral', 'GEM/1')"),
        "leads_tender_ref",
    )
    .await;
    run(
        &db,
        &format!("{lead}, tender_ref) VALUES ('Site', 'Asha', 'gem', 'GEM/1')"),
    )
    .await;
}
