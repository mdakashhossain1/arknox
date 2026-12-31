//! Mail to a client's owners and admins about their projects, one template per notice
//! kind and language. Sent by the `mail.project_notice` job (`crate::billing::notices`).
#![allow(non_upper_case_globals)]

use loco_rs::prelude::*;

use crate::pdf::labels::Language;

static created_en: Dir<'_> = include_dir!("src/mailers/billing/project_created/en");
static created_hi: Dir<'_> = include_dir!("src/mailers/billing/project_created/hi");
static created_ar: Dir<'_> = include_dir!("src/mailers/billing/project_created/ar");
static amount_en: Dir<'_> = include_dir!("src/mailers/billing/amount_changed/en");
static amount_hi: Dir<'_> = include_dir!("src/mailers/billing/amount_changed/hi");
static amount_ar: Dir<'_> = include_dir!("src/mailers/billing/amount_changed/ar");
static received_en: Dir<'_> = include_dir!("src/mailers/billing/payment_received/en");
static received_hi: Dir<'_> = include_dir!("src/mailers/billing/payment_received/hi");
static received_ar: Dir<'_> = include_dir!("src/mailers/billing/payment_received/ar");
static reversed_en: Dir<'_> = include_dir!("src/mailers/billing/payment_reversed/en");
static reversed_hi: Dir<'_> = include_dir!("src/mailers/billing/payment_reversed/hi");
static reversed_ar: Dir<'_> = include_dir!("src/mailers/billing/payment_reversed/ar");
static transfer_en: Dir<'_> = include_dir!("src/mailers/billing/transfer_decided/en");
static transfer_hi: Dir<'_> = include_dir!("src/mailers/billing/transfer_decided/hi");
static transfer_ar: Dir<'_> = include_dir!("src/mailers/billing/transfer_decided/ar");

static reversal_en: Dir<'_> = include_dir!("src/mailers/billing/gateway_reversal/en");
static reversal_hi: Dir<'_> = include_dir!("src/mailers/billing/gateway_reversal/hi");
static reversal_ar: Dir<'_> = include_dir!("src/mailers/billing/gateway_reversal/ar");

static service_bill_en: Dir<'_> = include_dir!("src/mailers/billing/service_bill/en");
static service_bill_hi: Dir<'_> = include_dir!("src/mailers/billing/service_bill/hi");
static service_bill_ar: Dir<'_> = include_dir!("src/mailers/billing/service_bill/ar");

static reminder_en: Dir<'_> = include_dir!("src/mailers/billing/payment_reminder/en");
static reminder_hi: Dir<'_> = include_dir!("src/mailers/billing/payment_reminder/hi");
static reminder_ar: Dir<'_> = include_dir!("src/mailers/billing/payment_reminder/ar");

/// A payment reminder listing the bills still to pay (`mail.payment_reminder`), in
/// `language`.
#[must_use]
pub const fn reminder_template(language: Language) -> &'static Dir<'static> {
    match language {
        Language::En => &reminder_en,
        Language::Hi => &reminder_hi,
        Language::Ar => &reminder_ar,
    }
}

/// The mail that the payment provider reported a refund or dispute and the balance did not
/// change (`mail.gateway_reversal`), in `language`.
#[must_use]
pub const fn reversal_template(language: Language) -> &'static Dir<'static> {
    match language {
        Language::En => &reversal_en,
        Language::Hi => &reversal_hi,
        Language::Ar => &reversal_ar,
    }
}

/// The mail that a bank transfer was approved or rejected (`mail.bank_transfer`), in
/// `language`.
#[must_use]
pub const fn transfer_template(language: Language) -> &'static Dir<'static> {
    match language {
        Language::En => &transfer_en,
        Language::Hi => &transfer_hi,
        Language::Ar => &transfer_ar,
    }
}

/// The kinds of project mail, one for each notice kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectMail {
    Created,
    AmountChanged,
    PaymentReceived,
    PaymentReversed,
    /// A monthly service's new bill, with a link to pay it.
    ServiceBill,
}

impl ProjectMail {
    pub const ALL: [Self; 5] = [
        Self::Created,
        Self::AmountChanged,
        Self::PaymentReceived,
        Self::PaymentReversed,
        Self::ServiceBill,
    ];

    /// The notice kind as stored in `project_notices.kind`.
    #[must_use]
    pub const fn kind(self) -> &'static str {
        match self {
            Self::Created => "project_created",
            Self::AmountChanged => "amount_changed",
            Self::PaymentReceived => "payment_received",
            Self::PaymentReversed => "payment_reversed",
            Self::ServiceBill => "service_bill",
        }
    }

    #[must_use]
    pub fn parse(kind: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|mail| mail.kind() == kind)
    }

    /// The template in `language`.
    #[must_use]
    pub const fn template(self, language: Language) -> &'static Dir<'static> {
        match (self, language) {
            (Self::Created, Language::En) => &created_en,
            (Self::Created, Language::Hi) => &created_hi,
            (Self::Created, Language::Ar) => &created_ar,
            (Self::AmountChanged, Language::En) => &amount_en,
            (Self::AmountChanged, Language::Hi) => &amount_hi,
            (Self::AmountChanged, Language::Ar) => &amount_ar,
            (Self::PaymentReceived, Language::En) => &received_en,
            (Self::PaymentReceived, Language::Hi) => &received_hi,
            (Self::PaymentReceived, Language::Ar) => &received_ar,
            (Self::PaymentReversed, Language::En) => &reversed_en,
            (Self::PaymentReversed, Language::Hi) => &reversed_hi,
            (Self::PaymentReversed, Language::Ar) => &reversed_ar,
            (Self::ServiceBill, Language::En) => &service_bill_en,
            (Self::ServiceBill, Language::Hi) => &service_bill_hi,
            (Self::ServiceBill, Language::Ar) => &service_bill_ar,
        }
    }
}

/// A store order's project, whose stored name is English, as mail and documents name it.
#[must_use]
pub fn store_order_label(number: &str, language: Language) -> String {
    match language {
        Language::En => format!("Store order {number}"),
        Language::Hi => format!("स्टोर ऑर्डर {number}"),
        Language::Ar => format!("طلب المتجر {number}"),
    }
}

/// How a payment was made, in the mail's language. Gateways keep their brand names.
#[must_use]
pub fn method_label(method: &str, language: Language) -> String {
    let label = match (method, language) {
        ("razorpay", _) => "Razorpay",
        ("cashfree", _) => "Cashfree",
        ("upi", _) => "UPI",
        ("bank_transfer", Language::En) => "Bank transfer",
        ("bank_transfer", Language::Hi) => "बैंक ट्रांसफ़र",
        ("bank_transfer", Language::Ar) => "تحويل مصرفي",
        ("card", Language::En) => "Card",
        ("card", Language::Hi) => "कार्ड",
        ("card", Language::Ar) => "بطاقة",
        ("cash", Language::En) => "Cash",
        ("cash", Language::Hi) => "नकद",
        ("cash", Language::Ar) => "نقدًا",
        ("cheque", Language::En) => "Cheque",
        ("cheque", Language::Hi) => "चेक",
        ("cheque", Language::Ar) => "شيك",
        ("balance", Language::En) => "Balance",
        ("balance", Language::Hi) => "बैलेंस",
        ("balance", Language::Ar) => "الرصيد",
        (_, Language::En) => "Other",
        (_, Language::Hi) => "अन्य",
        (_, Language::Ar) => "أخرى",
    };
    label.to_owned()
}

#[cfg(test)]
mod tests {
    use super::{method_label, ProjectMail};
    use crate::pdf::labels::Language;

    #[test]
    fn every_kind_has_every_language() {
        for mail in ProjectMail::ALL {
            assert_eq!(ProjectMail::parse(mail.kind()), Some(mail));
            for language in Language::ALL {
                let template = mail.template(language);
                for file in ["subject.t", "html.t", "text.t"] {
                    let body = template
                        .get_file(file)
                        .and_then(|file| file.contents_utf8())
                        .unwrap_or_default();
                    assert!(!body.trim().is_empty(), "{mail:?} {language:?} {file}");
                }
                let subject = template.get_file("subject.t").unwrap();
                assert!(
                    !subject.contents_utf8().unwrap().trim_end().contains('\n'),
                    "{mail:?} {language:?} subject has a line break"
                );
                let html = template
                    .get_file("html.t")
                    .unwrap()
                    .contents_utf8()
                    .unwrap();
                let direction = if language.rtl() { "rtl" } else { "ltr" };
                assert!(
                    html.contains(&format!("dir=\"{direction}\"")),
                    "{mail:?} {language:?}"
                );
            }
        }
    }

    /// Typed names (people, projects, instalments) are isolated in Arabic so their own
    /// punctuation keeps its order: `<bdi>` in HTML, FSI and PDI in plain text.
    #[test]
    fn arabic_templates_isolate_every_typed_value() {
        for mail in ProjectMail::ALL {
            let template = mail.template(Language::Ar);
            for file in ["subject.t", "html.t", "text.t"] {
                let body = template.get_file(file).unwrap().contents_utf8().unwrap();
                for field in ["name", "project", "row.title"] {
                    let bare = if file == "html.t" {
                        format!("{{{{{field} | escape}}}}")
                    } else {
                        format!("{{{{{field}}}}}")
                    };
                    let isolated = if file == "html.t" {
                        format!("<bdi>{bare}</bdi>")
                    } else {
                        format!("\u{2068}{bare}\u{2069}")
                    };
                    assert_eq!(
                        body.matches(&bare).count(),
                        body.matches(&isolated).count(),
                        "{mail:?} {file} {field}"
                    );
                }
            }
        }
    }

    #[test]
    fn every_method_has_a_label_in_every_language() {
        for method in [
            "razorpay",
            "cashfree",
            "bank_transfer",
            "upi",
            "card",
            "cash",
            "cheque",
            "other",
            "balance",
        ] {
            for language in Language::ALL {
                assert_ne!(method_label(method, language), "");
            }
        }
        assert_eq!(method_label("cash", Language::Hi), "नकद");
        assert_eq!(method_label("bank_transfer", Language::Ar), "تحويل مصرفي");
    }
}
