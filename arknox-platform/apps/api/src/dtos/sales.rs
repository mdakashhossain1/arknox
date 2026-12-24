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
    /// Clients see the account in their pay dialogs and on their balance page.
    pub clients: bool,
}

/// The bank account a client may pay into. Without `on`, no field is sent.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ClientBankResponse {
    pub on: bool,
    /// Whether the client may report a transfer for staff to approve.
    pub transfers: bool,
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub details: Option<ClientBankDetails>,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ClientBankDetails {
    pub holder: String,
    pub bank_name: String,
    pub account_number: String,
    pub ifsc: String,
    pub upi_id: String,
    pub swift: String,
    pub instructions: String,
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
    /// Whether clients may report transfers. Read-only here: saving the bank account
    /// ignores it; `PUT /admin/bank-transfers/switch` changes it.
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
    /// Only with a value.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub currency: Option<String>,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub lost_reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub client: Option<LeadClientResponse>,
    pub requirements: String,
    pub files: Vec<LeadFileResponse>,
    pub quotations: Vec<QuotationSummaryResponse>,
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
    /// Only with a value.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub currency: Option<String>,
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

/// A quotation line as the builder sends it. Quantity has at most two decimals.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct QuoteLine {
    pub pid: String,
    pub name: String,
    #[serde(default)]
    pub sac: String,
    pub quantity: f64,
    /// `fixed`, `hour`, `day` or `month`.
    pub unit: String,
    /// Minor units of the quotation's currency.
    #[ts(type = "number")]
    pub rate: i64,
    #[serde(default)]
    pub details: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct QuoteStage {
    pub pid: String,
    pub title: String,
    /// `percent` or `amount`.
    pub basis: String,
    /// Of the amount before tax, at most two decimals.
    #[serde(default)]
    pub percent: f64,
    #[serde(default)]
    #[ts(type = "number")]
    pub amount: i64,
    /// `acceptance`, `milestone` or `date`.
    pub due: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub date: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct QuoteSection {
    pub pid: String,
    pub heading: String,
    /// Rich text.
    pub body: String,
}

/// The blocks that may be left off the PDF.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS)]
#[allow(clippy::struct_excessive_bools)]
#[serde(rename_all = "camelCase")]
pub struct QuoteShow {
    pub company: bool,
    pub certificates: bool,
    pub bank: bool,
    pub signature: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct QuoteDocument {
    pub client_pid: String,
    pub title: String,
    pub currency: String,
    /// `YYYY-MM-DD`.
    pub valid_until: String,
    /// `en`, `hi` or `ar`.
    pub language: String,
    pub lines: Vec<QuoteLine>,
    #[ts(type = "number")]
    pub discount: i64,
    /// Only `auto` until the tax rules are settled.
    pub tax: String,
    pub stages: Vec<QuoteStage>,
    pub sections: Vec<QuoteSection>,
    /// Rich text.
    pub terms: String,
    pub show: QuoteShow,
}

#[derive(Debug, Clone, Serialize, TS)]
pub struct TaxLineResponse {
    /// `cgst`, `sgst` or `igst`.
    pub kind: String,
    /// Basis points.
    pub rate: i32,
    #[ts(type = "number")]
    pub amount: i64,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct QuoteTotalsResponse {
    #[ts(type = "number")]
    pub subtotal: i64,
    #[ts(type = "number")]
    pub discount: i64,
    #[ts(type = "number")]
    pub taxable: i64,
    pub taxes: Vec<TaxLineResponse>,
    #[ts(type = "number")]
    pub tax: i64,
    #[ts(type = "number")]
    pub total: i64,
    /// The tax rules are not settled yet, so tax figures are a sample.
    pub sample_tax: bool,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct QuoteVersionResponse {
    pub version: i32,
    pub issued_at: String,
    pub document: QuoteDocument,
    pub totals: QuoteTotalsResponse,
    /// Where staff download this version's PDF.
    pub pdf_url: String,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct QuotationActivityResponse {
    pub pid: String,
    pub at: String,
    /// `numbered` (the first issue, which gives the number), `issued` (a later version), `sent`, `opened`, `link_created`, `link_revoked`, `withdrawn`,
    /// `accepted`.
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub version: Option<i32>,
    /// For `sent`: the address it went to.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub to: Option<String>,
    /// For `sent`: `queued`, `sent` (the mail server took it) or `failed`.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub delivery: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub by: Option<String>,
}

/// How often the current version was opened by its link, and when last. `at` is there
/// whenever `count` is not 0.
#[derive(Debug, Clone, Default, Serialize, TS)]
pub struct OpenedResponse {
    #[ts(type = "number")]
    pub count: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub at: Option<String>,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct QuotationResponse {
    pub pid: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub number: Option<String>,
    /// `draft`, `sent`, `viewed`, `accepted`, `expired` or `withdrawn`.
    pub status: String,
    /// The draft's revision, to send back with the next save; 0 when there is no draft.
    pub revision: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub lead_pid: Option<String>,
    pub client: ClientResponse,
    pub versions: Vec<QuoteVersionResponse>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub draft: Option<QuoteDocument>,
    /// Of the draft when there is one, else of the latest version.
    pub totals: QuoteTotalsResponse,
    pub opened: OpenedResponse,
    pub activity: Vec<QuotationActivityResponse>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub link: Option<ViewLinkResponse>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub acceptance: Option<QuoteAcceptanceResponse>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub project: Option<QuoteProjectResponse>,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ViewLinkResponse {
    /// The client's page, with the token after `#`.
    pub url: String,
    /// The last day it opens, `YYYY-MM-DD`.
    pub expires_at: String,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct QuoteAcceptanceResponse {
    /// The day the client accepted, `YYYY-MM-DD`.
    pub at: String,
    pub version: i32,
    /// The staff member who recorded it, or the client's signer.
    pub by: String,
    /// `link`, or how staff heard of it: `purchase_order`, `signed_copy`, `email`, `other`.
    pub how: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub designation: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub reference: Option<String>,
    /// The proof file's name.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub proof: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub proof_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub note: Option<String>,
}

#[derive(Debug, Serialize, TS)]
pub struct QuoteProjectResponse {
    pub pid: String,
    pub name: String,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct QuotationSummaryResponse {
    pub pid: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub number: Option<String>,
    pub version: i32,
    pub client: String,
    pub client_pid: String,
    pub title: String,
    #[ts(type = "number")]
    pub total: i64,
    pub currency: String,
    pub status: String,
    pub valid_until: String,
}

#[derive(Debug, Default, Serialize, TS)]
pub struct QuotationCounts {
    #[ts(type = "number")]
    pub draft: i64,
    #[ts(type = "number")]
    pub sent: i64,
    #[ts(type = "number")]
    pub accepted: i64,
    #[ts(type = "number")]
    pub closed: i64,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct QuotationPage {
    pub items: Vec<QuotationSummaryResponse>,
    #[ts(type = "number")]
    pub total: u64,
    #[ts(type = "number")]
    pub total_unfiltered: u64,
    pub counts: QuotationCounts,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuotationQuery {
    pub view: Option<String>,
    pub q: Option<String>,
    pub client: Option<String>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

/// A new quotation, or a change to the draft of one.
#[derive(Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct QuotationSave {
    #[serde(default)]
    pub lead_pid: Option<String>,
    /// Required for a change: the revision the change was made on.
    #[serde(default)]
    pub revision: Option<i32>,
    pub document: QuoteDocument,
}

/// The send popup.
#[derive(Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct QuotationSend {
    pub to: String,
    /// Copy addresses, separated by commas.
    #[serde(default)]
    pub cc: String,
    pub subject: String,
    #[serde(default)]
    pub message: String,
    pub attach: bool,
    /// `YYYY-MM-DD`.
    pub link_expires_on: String,
}

#[derive(Debug, Serialize, TS)]
pub struct SellerResponse {
    pub country: String,
    pub state: String,
}

/// What the quotation builder starts from.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SalesDefaultsResponse {
    /// Basis points.
    pub tax_rate: i32,
    pub seller: SellerResponse,
    /// Rich text.
    pub terms: String,
    pub company_name: String,
    /// Today in the billing time zone (`YYYY-MM-DD`): the latest acceptance date and the
    /// earliest link date the server takes.
    pub today: String,
    /// Who sales mail comes from; absent when no sender is on for it.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub sender: Option<SenderResponse>,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SenderResponse {
    pub from_name: String,
    pub from_address: String,
}

/// The client's page. Only what the page shows: no ids, staff names, lead data or full email.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PublicQuotationResponse {
    /// `open`, `expired` or `accepted`.
    pub state: String,
    pub number: String,
    pub version: i32,
    pub title: String,
    /// `en`, `hi` or `ar`.
    pub language: String,
    pub currency: String,
    /// `YYYY-MM-DD`.
    pub valid_until: String,
    /// The last day the link opens, `YYYY-MM-DD`.
    pub link_expires_on: String,
    pub company: PublicPartyResponse,
    pub client: String,
    pub lines: Vec<PublicLineResponse>,
    pub stages: Vec<PublicStageResponse>,
    pub sections: Vec<PublicSectionResponse>,
    /// Rich text; English stays the authoritative text.
    pub terms: String,
    pub totals: QuoteTotalsResponse,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub accepted: Option<PublicAcceptedResponse>,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PublicPartyResponse {
    pub name: String,
    pub lines: Vec<String>,
    pub tax_id: String,
    pub email: String,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PublicLineResponse {
    pub name: String,
    pub details: String,
    pub quantity: f64,
    pub unit: String,
    #[ts(type = "number")]
    pub rate: i64,
    #[ts(type = "number")]
    pub amount: i64,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PublicStageResponse {
    pub title: String,
    #[ts(type = "number")]
    pub amount: i64,
    /// `acceptance`, `milestone` or `date`.
    pub due: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub date: Option<String>,
}

#[derive(Debug, Serialize, TS)]
pub struct PublicSectionResponse {
    pub heading: String,
    /// Rich text.
    pub body: String,
}

#[derive(Debug, Serialize, TS)]
pub struct PublicAcceptedResponse {
    /// `YYYY-MM-DD`.
    pub on: String,
    pub name: String,
}

/// Every public call carries the token in the body, never in the address.
#[derive(Debug, Deserialize, TS)]
pub struct QuotationLinkToken {
    pub token: String,
}

#[derive(Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct QuotationLinkAccept {
    pub token: String,
    /// The version on screen.
    pub version: i32,
    pub code: String,
    /// The ticket `/code` answered to this browser.
    #[serde(default)]
    pub ticket: String,
    pub name: String,
    #[serde(default)]
    pub designation: String,
    pub agreed: bool,
}
