// sea-orm writes `pub enum Relation {}` for tables with no relations, and
// `cargo loco db entities` rewrites these files, so the allow lives here.
// `unknown_lints` keeps toolchains older than the `empty_enums` lint quiet.
#[allow(unknown_lints, clippy::empty_enums)]
pub mod _entities;
pub mod account_codes;
pub mod api_keys;
pub mod audit_logs;
pub mod balance_entries;
pub mod bank_account;
pub mod bank_references;
pub mod billing_profiles;
pub mod billing_settings;
pub mod certificates;
pub mod client_profiles;
pub mod company_profile;
pub mod exchange_rate_holds;
pub mod exchange_rates;
pub mod files;
pub mod gateway_orders;
pub mod google_identities;
pub mod instalments;
pub mod jobs;
pub mod lead_files;
pub mod leads;
pub mod mail_connections;
pub mod mail_purposes;
pub mod mail_senders;
pub mod memberships;
pub mod organizations;
pub mod payment_allocations;
pub mod platform_settings;
pub mod project_changes;
pub mod project_notices;
pub mod project_payments;
pub mod project_totals;
pub mod projects;
pub mod quotation_activity;
pub mod quotation_codes;
pub mod quotation_counter;
pub mod quotation_versions;
pub mod quotations;
pub mod social_links;
pub mod staff;
pub mod staff_backup_codes;
pub mod staff_sessions;
pub mod users;
