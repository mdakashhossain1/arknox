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

    /// The language with this code (`en`, `hi` or `ar`), if it is one Arknox writes in.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        match code {
            "en" => Some(Self::En),
            "hi" => Some(Self::Hi),
            "ar" => Some(Self::Ar),
            _ => None,
        }
    }

    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Hi => "hi",
            Self::Ar => "ar",
        }
    }

    #[must_use]
    pub const fn rtl(self) -> bool {
        matches!(self, Self::Ar)
    }

    /// A date as mail in this language writes it, such as "19 दिसंबर 2026".
    #[must_use]
    pub fn mail_date(self, day: chrono::NaiveDate) -> String {
        use chrono::Datelike;
        let labels = self.labels();
        let month = usize::try_from(day.month0())
            .ok()
            .and_then(|index| labels.months.get(index))
            .map_or_else(|| day.month().to_string(), Clone::clone);
        // Placeholders are written as `{name}` in the label files.
        let placeholder = |name: &str| format!("{{{name}}}");
        labels
            .mail_date
            .replace(&placeholder("day"), &day.day().to_string())
            .replace(&placeholder("month"), &month)
            .replace(&placeholder("year"), &day.year().to_string())
    }

    /// A month as mail in this language writes it, such as "January 2027".
    #[must_use]
    pub fn mail_month(self, day: chrono::NaiveDate) -> String {
        use chrono::Datelike;
        let month = usize::try_from(day.month0())
            .ok()
            .and_then(|index| self.labels().months.get(index))
            .map_or_else(|| day.month().to_string(), Clone::clone);
        format!("{month} {}", day.year())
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
    /// A date in mail, with `{day}`, `{month}` and `{year}`.
    pub mail_date: String,
    /// The twelve month names, January first.
    pub months: Vec<String>,
    pub stage: String,
    pub terms: String,
    pub bank: String,
    pub account_number: String,
    pub registrations: String,
    pub signatory: String,
    #[serde(rename = "for")]
    pub for_company: String,
    pub language_preview: String,
    pub receipt: String,
    pub received_from: String,
    pub project: String,
    pub paid_on: String,
    pub method: String,
    pub reference: String,
    pub amount_before_tax: String,
    pub received: String,
    pub added_to_balance: String,
    pub charged: String,
    /// `{date}` is filled in.
    pub reversed_on: String,
    pub receipt_note: String,
    pub tax_invoice: String,
    pub credit_note: String,
    pub original_for_recipient: String,
    pub sold_by: String,
    pub billing_address: String,
    pub place_of_supply: String,
    pub state_code: String,
    pub receipt_number: String,
    pub invoice_number: String,
    pub credit_note_number: String,
    pub due_date: String,
    pub sl_no: String,
    pub net_amount: String,
    pub tax_rate: String,
    pub tax_type: String,
    pub tax_amount: String,
    pub tax_none: String,
    pub amount_in_words: String,
    pub reverse_charge: String,
    pub authorized_signatory: String,
    pub scan_to_verify: String,
    pub no_payment_due: String,
    pub support_note: String,
    pub all_amounts_in: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_language_has_every_label() {
        for language in Language::ALL {
            let labels = language.labels();
            assert!(!labels.quotation.is_empty() && !labels.language_preview.is_empty());
            assert_eq!(labels.months.len(), 12);
        }
    }

    #[test]
    fn mail_dates_follow_the_document_language() {
        let day = chrono::NaiveDate::from_ymd_opt(2026, 12, 19).unwrap();
        assert_eq!(Language::En.mail_date(day), "19 December 2026");
        assert_eq!(Language::Hi.mail_date(day), "19 दिसंबर 2026");
        assert_eq!(Language::Ar.mail_date(day), "19 ديسمبر 2026");
        assert_eq!(Language::En.mail_month(day), "December 2026");
        assert_eq!(Language::Hi.mail_month(day), "दिसंबर 2026");
    }
}
