//! The clients, company and leads API contract; it mirrors `apps/admin/src/data/sales.ts`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::staff::MoneyResponse;

/// A list page as the admin app reads it.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ListPage<T: TS> {
    pub items: Vec<T>,
    #[ts(type = "number")]
    pub total: u64,
    #[ts(type = "number")]
    pub total_unfiltered: u64,
}

#[derive(Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ClientInput {
    pub legal_name: String,
    #[serde(default)]
    pub contact_name: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub phone: String,
    #[serde(default)]
    pub country: String,
    #[serde(default)]
    pub state: String,
    #[serde(default)]
    pub tax_id: String,
    #[serde(default)]
    pub address: String,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ClientResponse {
    pub pid: String,
    pub legal_name: String,
    pub contact_name: String,
    pub email: String,
    pub phone: String,
    pub country: String,
    pub state: String,
    pub tax_id: String,
    pub address: String,
    /// The client has members who can sign in.
    pub account: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub status: Option<String>,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ClientSummaryResponse {
    #[serde(flatten)]
    pub client: ClientResponse,
    #[ts(type = "number")]
    pub projects: i64,
    pub owed: Vec<MoneyResponse>,
    /// Why the row matched a search when its name does not show it.
    #[serde(rename = "match", skip_serializing_if = "Option::is_none")]
    #[ts(rename = "match", optional)]
    pub matched: Option<MatchResponse>,
}

#[derive(Debug, Serialize, TS)]
pub struct MatchResponse {
    /// `email` or `prefix`.
    pub kind: String,
    pub value: String,
}

#[derive(Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ClientQuery {
    pub account: Option<String>,
    pub status: Option<String>,
    pub attention: Option<String>,
    pub q: Option<String>,
    pub sort: Option<String>,
    pub dir: Option<String>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

#[derive(Debug, Deserialize, TS)]
pub struct EmailQuery {
    pub email: String,
}

#[derive(Debug, Serialize, TS)]
pub struct CreatedResponse {
    pub pid: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CompanyDetails {
    pub legal_name: String,
    pub trade_name: String,
    pub business_type: String,
    pub website: String,
    pub email: String,
    pub phone: String,
    pub address: String,
    pub city: String,
    pub state: String,
    pub postal_code: String,
    pub country: String,
}

#[derive(Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CompanyDetailsInput {
    pub details: CompanyDetails,
    pub code: String,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct StoredFileResponse {
    pub name: String,
    #[ts(type = "number")]
    pub size: i64,
    pub url: String,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CertificateResponse {
    pub pid: String,
    pub name: String,
    pub number: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub until: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub next_audit: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub file: Option<StoredFileResponse>,
    pub show: bool,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BankSummaryResponse {
    pub bank_name: String,
    /// The last four characters of the account number; the rest never leaves Payments.
    pub account_ending: String,
    pub code: String,
    pub show: bool,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SignatureResponse {
    pub name: String,
    pub role: String,
    pub show: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub image: Option<StoredFileResponse>,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CompanyResponse {
    pub details: CompanyDetails,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub logo: Option<StoredFileResponse>,
    pub registrations: Vec<CertificateResponse>,
    pub bank: BankSummaryResponse,
    pub signature: SignatureResponse,
    pub default_terms: String,
}

#[derive(Debug, Deserialize, TS)]
pub struct TermsInput {
    pub terms: String,
}

#[derive(Debug, Deserialize, TS)]
pub struct CodeInput {
    pub code: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BankTransfer {
    pub on: bool,
    pub holder: String,
    pub bank_name: String,
    pub account_number: String,
    pub ifsc: String,
    pub upi_id: String,
    pub swift: String,
    pub instructions: String,
}

#[derive(Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BankTransferInput {
    #[serde(flatten)]
    pub bank: BankTransfer,
    pub code: String,
}

#[derive(Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OnDocumentsInput {
    pub show: bool,
    pub code: String,
}

#[derive(Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LeadInput {
    pub title: String,
    pub source: String,
    #[serde(default)]
    pub tender_number: String,
    pub contact_name: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub phone: String,
    #[serde(default)]
    pub country: String,
    /// Minor units of `currency`; 0 when unknown.
    #[serde(default)]
    #[ts(type = "number")]
    pub value: i64,
    #[serde(default)]
    pub currency: String,
    pub client_pid: Option<String>,
}

#[derive(Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LeadChange {
    pub details: Option<LeadInput>,
    pub status: Option<String>,
    pub lost_reason: Option<String>,
    pub requirements: Option<String>,
}

#[derive(Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LeadQuery {
    pub tab: Option<String>,
    pub source: Option<String>,
    pub q: Option<String>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LeadClientResponse {
    pub pid: String,
    pub name: String,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LeadFileResponse {
    pub pid: String,
    pub name: String,
    #[ts(type = "number")]
    pub size: i64,
    pub added_at: String,
    pub url: String,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LeadResponse {
    pub pid: String,
    pub title: String,
    pub source: String,
    pub tender_number: String,
    pub contact_name: String,
    pub email: String,
    pub phone: String,
    pub country: String,
    #[ts(type = "number")]
    pub value: i64,
    pub currency: String,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub lost_reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub client: Option<LeadClientResponse>,
    pub requirements: String,
    pub files: Vec<LeadFileResponse>,
    /// Filled once quotations are built.
    #[ts(type = "never[]")]
    pub quotations: Vec<()>,
    pub updated_at: String,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LeadSummaryResponse {
    pub pid: String,
    pub title: String,
    pub source: String,
    pub status: String,
    #[ts(type = "number")]
    pub value: i64,
    pub currency: String,
    pub updated_at: String,
    pub contact: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub client_pid: Option<String>,
}

#[derive(Debug, Default, Serialize, TS)]
pub struct LeadCounts {
    #[ts(type = "number")]
    pub open: i64,
    #[ts(type = "number")]
    pub won: i64,
    #[ts(type = "number")]
    pub lost: i64,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LeadPage {
    pub items: Vec<LeadSummaryResponse>,
    #[ts(type = "number")]
    pub total: u64,
    #[ts(type = "number")]
    pub total_unfiltered: u64,
    pub counts: LeadCounts,
}
