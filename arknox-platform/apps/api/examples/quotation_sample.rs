//! Writes the sample quotation PDF the user approves before quotations are built (build
//! step 1 in `docs/specs/sales-backend.md`). The company facts are those in
//! `docs/specs/sales-documents.md`; the client, items and bank are made up.
//!
//! ```sh
//! PDF_FONTS_DIR=/usr/share/fonts/truetype/noto TECTONIC=tectonic \
//!   cargo run --example quotation_sample -- quotation-sample.pdf
//! ```
//! `TECTONIC_BUNDLE` picks another bundle, such as a local folder of TeX files;
//! `TECTONIC_OFFLINE` forbids downloads once the cache is warm.

use std::path::PathBuf;

use arknox_api::{
    money,
    pdf::{
        self,
        labels::Language,
        quotation::{Line, Party, Quotation, Stage, Tax},
        PdfSettings,
    },
};
use chrono::NaiveDate;

fn sample() -> Quotation {
    let lines = vec![
        Line {
            description:
                "Business website: design, development and launch (वेबसाइट डिज़ाइन और विकास)"
                    .to_owned(),
            quantity_milli: 1000,
            unit_price: 12_000_000,
            amount: 12_000_000,
        },
        Line {
            description:
                "Arabic language mobile app for Android: تطبيق جوال باللغة العربية لنظام أندرويد"
                    .to_owned(),
            quantity_milli: 1000,
            unit_price: 9_000_000,
            amount: 9_000_000,
        },
        Line {
            description: "SEO and hosting support, per month (एसईओ और होस्टिंग सहायता)".to_owned(),
            quantity_milli: 1500,
            unit_price: 2_000_000,
            amount: 3_000_000,
        },
    ];
    let subtotal: i64 = lines.iter().map(|line| line.amount).sum();
    let discount = 1_000_000;
    let taxable = subtotal - discount;
    let half = money::tax(taxable, 1800) / 2;
    let taxes = vec![
        Tax {
            name: "CGST".to_owned(),
            rate_bp: 900,
            amount: half,
        },
        Tax {
            name: "SGST".to_owned(),
            rate_bp: 900,
            amount: money::tax(taxable, 1800) - half,
        },
    ];
    let total = taxable + taxes.iter().map(|tax| tax.amount).sum::<i64>();
    Quotation {
        language: Language::En,
        number: Some("Q-0001".to_owned()),
        draft: true,
        date: NaiveDate::from_ymd_opt(2026, 12, 19).expect("date"),
        valid_until: NaiveDate::from_ymd_opt(2027, 1, 18).expect("date"),
        subject: "Website and Arabic mobile app (नमूना कोटेशन / عرض سعر نموذجي)".to_owned(),
        currency: "INR".to_owned(),
        company: Party {
            name: "ARKnox".to_owned(),
            lines: vec![
                "Akash Hossain (proprietor)".to_owned(),
                "Tripura, India".to_owned(),
                "support@arknox.in · +91 87873 88949".to_owned(),
            ],
            tax_id: Some("GSTIN 16BIHPH4252H1ZE".to_owned()),
        },
        client: Party {
            name: "नमूना ट्रेडर्स प्राइवेट लिमिटेड (Sample Traders Pvt Ltd)".to_owned(),
            lines: vec![
                "12, Sample Road, Agartala, Tripura 799001".to_owned(),
                "Contact: Riya Sharma (रिया शर्मा)".to_owned(),
                "Gulf office: مكتب دبي، شارع الشيخ زايد 12".to_owned(),
            ],
            tax_id: Some("16AAAAA0000A1Z0 (sample)".to_owned()),
        },
        lines,
        subtotal,
        discount,
        taxes,
        sample_tax: true,
        total,
        stages: vec![
            Stage {
                name: "Advance on acceptance (अग्रिम)".to_owned(),
                amount: total * 4 / 10,
            },
            Stage {
                name: "On delivery of the website and app".to_owned(),
                amount: total - total * 4 / 10,
            },
        ],
        terms: vec![
            "Prices are valid until the date above.".to_owned(),
            "Work starts after the advance is received.".to_owned(),
            "Special characters print as text: \\input{x} $5 & 10% #1 ~ ^ _ { } [ ] *".to_owned(),
        ],
        bank: vec![
            "Sample Bank (sample), account ending 1234".to_owned(),
            "IFSC SAMP0001234".to_owned(),
        ],
        registrations: vec![
            "GSTIN 16BIHPH4252H1ZE · Udyam UDYAM-TR-02-0007126".to_owned(),
            "ISO 9001:2015 E20240913795".to_owned(),
        ],
        preview: vec![Language::Hi, Language::Ar],
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt().init();
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "quotation-sample.pdf".to_owned());
    let mut settings = PdfSettings::default();
    if let Some(program) = std::env::var_os("TECTONIC") {
        settings.tectonic = PathBuf::from(program);
    }
    if let Some(fonts) = std::env::var_os("PDF_FONTS_DIR") {
        settings.fonts_dir = PathBuf::from(fonts);
    }
    settings.bundle = std::env::var("TECTONIC_BUNDLE").ok();
    // The first run downloads Tectonic's bundle; set TECTONIC_OFFLINE once it is cached.
    settings.only_cached = std::env::var_os("TECTONIC_OFFLINE").is_some();
    let started = std::time::Instant::now();
    let pdf = pdf::compile(&settings, sample().document()).await?;
    std::fs::write(&out, &pdf)?;
    println!(
        "{out}: {} bytes in {} ms",
        pdf.len(),
        started.elapsed().as_millis()
    );
    Ok(())
}
