//! The store API contract (`docs/specs/store.md`). Amounts are minor units of `currency`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Text in the three languages; English is required, the others fall back to it.
#[derive(Debug, Clone, Default, Serialize, Deserialize, TS)]
pub struct Localized {
    pub en: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub hi: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub ar: Option<String>,
}

#[derive(Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CategoryInput {
    pub slug: String,
    pub name: Localized,
    #[serde(default)]
    pub position: i32,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CategoryResponse {
    pub pid: String,
    pub slug: String,
    pub name: Localized,
    pub position: i32,
    pub products: u32,
}

#[derive(Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ProductInput {
    pub slug: String,
    #[serde(default)]
    pub category_pid: Option<String>,
    pub title: Localized,
    #[serde(default)]
    pub summary: Localized,
    /// Rich text from the editor; cleaned on save.
    #[serde(default)]
    pub description: Localized,
    pub currency: String,
    #[ts(type = "number")]
    pub price: i64,
    pub download_limit: i16,
    pub download_days: i16,
}

#[derive(Debug, Deserialize, TS)]
pub struct ProductStatusInput {
    /// `active` or `inactive`.
    pub status: String,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ImageResponse {
    pub pid: String,
    /// Where anyone can load the picture while the product is on sale.
    pub url: String,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ProductFileResponse {
    pub pid: String,
    pub name: String,
    pub content_type: String,
    #[ts(type = "number")]
    pub size: i64,
    pub added_at: String,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AdminProductResponse {
    pub pid: String,
    pub slug: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub category_pid: Option<String>,
    pub title: Localized,
    pub summary: Localized,
    pub description: Localized,
    pub currency: String,
    #[ts(type = "number")]
    pub price: i64,
    pub status: String,
    pub download_limit: i16,
    pub download_days: i16,
    pub images: Vec<ImageResponse>,
    pub files: Vec<ProductFileResponse>,
    pub orders: u32,
    pub updated_at: String,
}

/// A product as the public catalog shows it, in one language.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PublicProductResponse {
    pub pid: String,
    pub slug: String,
    pub title: String,
    pub summary: String,
    /// Cleaned rich text; only in a single product's answer.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub description: Option<String>,
    pub currency: String,
    #[ts(type = "number")]
    pub price: i64,
    /// The price with tax, as a checkout would charge it.
    #[ts(type = "number")]
    pub gross: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub category: Option<PublicCategoryResponse>,
    pub images: Vec<String>,
    pub files: u32,
    pub download_limit: i16,
    pub download_days: i16,
    /// The tax rate in basis points: a cart's total is the sum of its prices with this tax,
    /// rounded half up once.
    pub tax_rate_bp: i32,
    pub updated_at: String,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PublicCategoryResponse {
    pub slug: String,
    pub name: String,
}

#[derive(Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LanguageQuery {
    pub lang: Option<String>,
}

#[derive(Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OrderInput {
    /// Public ids of the products bought, each once.
    pub products: Vec<String>,
    /// `balance` pays now from the balance; `later` leaves the bill to pay online or by
    /// bank transfer on its project.
    pub pay: String,
    /// The total with tax the client was shown, in minor units, and its currency. When sent
    /// and not what would be charged, nothing is placed (`price_changed`).
    #[ts(optional, type = "number")]
    pub expected_total: Option<i64>,
    #[ts(optional)]
    pub currency: Option<String>,
}

#[derive(Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OrderStatusInput {
    /// `open`, `cancelled` or `refunded`.
    pub status: String,
    pub note: String,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OrderFileResponse {
    pub pid: String,
    pub name: String,
    #[ts(type = "number")]
    pub size: i64,
    pub downloads: u32,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OrderItemResponse {
    pub pid: String,
    pub product_pid: String,
    pub product_slug: String,
    pub title: String,
    #[ts(type = "number")]
    pub price: i64,
    pub download_limit: i16,
    pub download_days: i16,
    /// Until when this item's files can be downloaded, once paid.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub downloads_until: Option<String>,
    pub files: Vec<OrderFileResponse>,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OrderReceiptResponse {
    pub payment_pid: String,
    pub paid_on: String,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DownloadLogResponse {
    pub pid: String,
    pub at: String,
    pub file: String,
    /// `client` or `staff`.
    pub by: String,
    pub name: String,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OrderResponse {
    pub pid: String,
    pub number: String,
    pub placed_at: String,
    /// `awaiting_payment`, `paid`, `cancelled` or `refunded`.
    pub state: String,
    /// Staff only: the note of the last status change.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub note: Option<String>,
    pub currency: String,
    #[ts(type = "number")]
    pub subtotal: i64,
    #[ts(type = "number")]
    pub tax: i64,
    #[ts(type = "number")]
    pub total: i64,
    #[ts(type = "number")]
    pub paid: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub paid_at: Option<String>,
    /// Until when the first of the items can be downloaded, once paid.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub downloads_until: Option<String>,
    pub project_pid: String,
    pub instalment_pid: String,
    pub items: Vec<OrderItemResponse>,
    pub receipts: Vec<OrderReceiptResponse>,
    /// Staff only: the client and who placed it.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub client: Option<super::billing::ClientResponse>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub placed_by: Option<String>,
    /// Staff only: every download of the order's files.
    pub download_log: Vec<DownloadLogResponse>,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DownloadLinkResponse {
    pub url: String,
    pub expires_at: String,
}
