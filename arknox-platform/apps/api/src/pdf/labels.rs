//! The words printed on documents, one file per document language in `templates/pdf/labels`.
//! Every language has every key; a test checks it.

use std::sync::OnceLock;

use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    En,
    Hi,
    Ar,
}

impl Language {
    pub const ALL: [Self; 3] = [Self::En, Self::Hi, Self::Ar];

    #[must_use]
    pub const fn rtl(self) -> bool {
        matches!(self, Self::Ar)
    }

    /// # Panics
    ///
    /// When a label file built into the binary is not valid; a test reads all of them.
    #[must_use]
    pub fn labels(self) -> &'static Labels {
        static LABELS: OnceLock<[Labels; 3]> = OnceLock::new();
        let all = LABELS.get_or_init(|| {
            [
                include_str!("../../templates/pdf/labels/en.json"),
                include_str!("../../templates/pdf/labels/hi.json"),
                include_str!("../../templates/pdf/labels/ar.json"),
            ]
            .map(|json| serde_json::from_str(json).expect("document labels are valid"))
        });
        &all[self as usize]
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Labels {
    pub quotation: String,
    pub draft: String,
    pub number: String,
    pub date: String,
    pub valid_until: String,
    pub from: String,
    pub bill_to: String,
    pub tax_id: String,
    pub subject: String,
    pub item: String,
    pub description: String,
    pub quantity: String,
    pub unit_price: String,
    pub unit: String,
    pub unit_fixed: String,
    pub unit_hour: String,
    pub unit_day: String,
    pub unit_month: String,
    pub sac: String,
    pub tax: String,
    pub due: String,
    pub due_acceptance: String,
    pub due_milestone: String,
    pub amount: String,
    pub subtotal: String,
    pub discount: String,
    pub total: String,
    pub sample: String,
    pub sample_tax_note: String,
    pub payment_schedule: String,
    pub stage_tax_note: String,
    /// The button in the mail that sends a quotation.
    pub mail_view: String,
    pub mail_attached: String,
    /// The acceptance code mail; `{number}` and `{code}` are filled in.
    pub mail_code_subject: String,
    pub mail_code: String,
    /// The confirmation after a client accepts; `{number}`, `{version}`, `{date}` and
    /// `{name}` are filled in.
    pub mail_accepted_subject: String,
    pub mail_accepted: String,
    pub stage: String,
    pub terms: String,
    pub bank: String,
    pub account_number: String,
    pub registrations: String,
    pub signatory: String,
    #[serde(rename = "for")]
    pub for_company: String,
    pub language_preview: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_language_has_every_label() {
        for language in Language::ALL {
            let labels = language.labels();
            assert!(!labels.quotation.is_empty() && !labels.language_preview.is_empty());
        }
    }
}
