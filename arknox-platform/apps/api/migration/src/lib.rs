#![allow(elided_lifetimes_in_paths)]
#![allow(clippy::wildcard_imports)]
pub use sea_orm_migration::prelude::*;
mod m20220101_000001_users;
mod m20261212_000001_platform_core;
mod m20261213_000001_staff_auth;
mod m20261213_000002_billing_ledger;
mod m20261213_000003_billing_projects;
mod m20261213_000004_reversal_notice;
mod m20261219_000001_exchange_rates;
mod m20261219_000001_jobs;
mod m20261219_000001_sales_core;
mod m20261219_000002_sales;
mod m20261219_000010_email;
mod m20261219_000020_gateway_orders;
mod m20261219_000030_exchange_rate_holds;
mod m20261219_000040_organization_suspension;
mod m20261219_000050_quotation_mail;
mod m20261220_000001_quotation_code_requester;
mod m20261221_000001_user_language;
mod m20261221_000002_project_created_notice;
mod m20261221_000003_bank_for_clients;
mod m20261221_000004_project_gateway_orders;
mod m20261221_000005_user_phone_avatar;
mod m20261221_000006_schedule_runs;
mod m20261221_000007_jobs_list_index;
mod m20261221_000010_bank_transfers;
mod m20261221_000020_payment_reminders;
mod m20261221_000030_receipts;
mod m20261221_000101_account_codes;
mod m20261221_000102_platform_settings;
mod m20261221_000103_birthdays;
mod m20261221_000104_google_sign_in;
mod m20261221_000105_phone_verification;
mod m20261221_000201_content;
mod m20261221_000210_recurring_services;
mod m20261221_000211_store;
mod m20261223_000001_order_item_titles;
mod m20261224_000001_account_link_hashes;
mod m20261224_000101_forget_store_buyer;
mod m20261224_000102_store_order_pay;
mod m20261224_000103_closed_order_bills;
mod m20261224_000104_project_totals_zone;
mod m20261224_000201_quotation_request_key;
mod m20261224_000202_gateway_uncredited;
mod m20261224_000203_organization_invitations;
mod m20261224_000204_gateway_reversals;
mod m20261224_000301_activity_log;
mod m20261224_000302_tour_and_attention;
mod m20261225_000401_staff_bot_check;
mod m20261225_000501_range_filter;
mod m20261231_000601_contact_messages;
mod m20261231_000701_oauth_providers;
mod m20261231_000801_cashfree_gateway;
mod m20261231_000802_gateway_order_key_per_organization;
mod m20270101_000001_mcp_tokens;
mod m20270101_000010_hosting;
mod m20270102_000010_kyc;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20220101_000001_users::Migration),
            Box::new(m20261212_000001_platform_core::Migration),
            Box::new(m20261213_000001_staff_auth::Migration),
            Box::new(m20261213_000002_billing_ledger::Migration),
            Box::new(m20261213_000003_billing_projects::Migration),
            Box::new(m20261213_000004_reversal_notice::Migration),
            Box::new(m20261219_000001_exchange_rates::Migration),
            Box::new(m20261219_000001_jobs::Migration),
            Box::new(m20261219_000001_sales_core::Migration),
            Box::new(m20261219_000002_sales::Migration),
            Box::new(m20261219_000010_email::Migration),
            Box::new(m20261219_000020_gateway_orders::Migration),
            Box::new(m20261219_000030_exchange_rate_holds::Migration),
            Box::new(m20261219_000040_organization_suspension::Migration),
            Box::new(m20261219_000050_quotation_mail::Migration),
            Box::new(m20261220_000001_quotation_code_requester::Migration),
            Box::new(m20261221_000001_user_language::Migration),
            Box::new(m20261221_000002_project_created_notice::Migration),
            Box::new(m20261221_000003_bank_for_clients::Migration),
            Box::new(m20261221_000004_project_gateway_orders::Migration),
            Box::new(m20261221_000005_user_phone_avatar::Migration),
            Box::new(m20261221_000006_schedule_runs::Migration),
            Box::new(m20261221_000007_jobs_list_index::Migration),
            Box::new(m20261221_000010_bank_transfers::Migration),
            Box::new(m20261221_000020_payment_reminders::Migration),
            Box::new(m20261221_000030_receipts::Migration),
            Box::new(m20261221_000101_account_codes::Migration),
            Box::new(m20261221_000102_platform_settings::Migration),
            Box::new(m20261221_000103_birthdays::Migration),
            Box::new(m20261221_000104_google_sign_in::Migration),
            Box::new(m20261221_000105_phone_verification::Migration),
            Box::new(m20261221_000201_content::Migration),
            Box::new(m20261221_000210_recurring_services::Migration),
            Box::new(m20261221_000211_store::Migration),
            Box::new(m20261223_000001_order_item_titles::Migration),
            Box::new(m20261224_000001_account_link_hashes::Migration),
            Box::new(m20261224_000101_forget_store_buyer::Migration),
            Box::new(m20261224_000102_store_order_pay::Migration),
            Box::new(m20261224_000103_closed_order_bills::Migration),
            Box::new(m20261224_000104_project_totals_zone::Migration),
            Box::new(m20261224_000201_quotation_request_key::Migration),
            Box::new(m20261224_000202_gateway_uncredited::Migration),
            Box::new(m20261224_000203_organization_invitations::Migration),
            Box::new(m20261224_000204_gateway_reversals::Migration),
            Box::new(m20261224_000301_activity_log::Migration),
            Box::new(m20261224_000302_tour_and_attention::Migration),
            Box::new(m20261225_000401_staff_bot_check::Migration),
            Box::new(m20261225_000501_range_filter::Migration),
            Box::new(m20261231_000601_contact_messages::Migration),
            Box::new(m20261231_000701_oauth_providers::Migration),
            Box::new(m20261231_000801_cashfree_gateway::Migration),
            Box::new(m20261231_000802_gateway_order_key_per_organization::Migration),
            Box::new(m20270101_000001_mcp_tokens::Migration),
            Box::new(m20270101_000010_hosting::Migration),
            Box::new(m20270102_000010_kyc::Migration),
            // inject-above (do not remove this comment)
        ]
    }
}
