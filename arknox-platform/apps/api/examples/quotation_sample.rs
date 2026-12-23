//! Writes the sample quotation PDF the user approves before quotations are built (build
//! step 1 in `docs/specs/sales-backend.md`). The company facts are those in
//! `docs/specs/sales-documents.md`; the client, items and bank are made up.
//!
//! ```sh
//! PDF_FONTS_DIR=/usr/share/fonts/truetype/noto TECTONIC=tectonic \
//!   cargo run --example quotation_sample -- quotation-sample.pdf en
//! ```
//! The second argument is the document language: `en` (the default), `hi` or `ar`.
//! `TECTONIC_BUNDLE` picks another bundle, such as a local folder of TeX files;
//! `TECTONIC_OFFLINE` forbids downloads once the cache is warm.

use std::path::PathBuf;

use arknox_api::{
    money,
    pdf::{
        self,
        labels::Language,
        places,
        quotation::{Due, Line, Party, Quotation, Section, Signature, Stage, Tax, TaxKind, Unit},
        Image, PdfSettings, DEFAULT_LOGO,
    },
};
use chrono::NaiveDate;

fn line(name: &str, details: &str, quantity: i64, unit: Unit, unit_price: i64) -> Line {
    Line {
        name: name.to_owned(),
        details: details.to_owned(),
        sac: "998314".to_owned(),
        quantity,
        unit,
        unit_price,
        amount: (quantity * unit_price + 50) / 100,
    }
}

fn place(language: Language) -> String {
    places::joined(
        language,
        &[
            "Agartala",
            &places::region(language, "IN", "16"),
            "799001",
            places::country(language, "IN"),
        ],
    )
}

fn parties(language: Language) -> (Party, Party) {
    (
        Party {
            name: "ARKnox".to_owned(),
            lines: vec![
                "Akash Hossain (proprietor)".to_owned(),
                place(language),
                "support@arknox.in · +91 87873 88949".to_owned(),
            ],
            tax_id: Some("GSTIN 16BIHPH4252H1ZE".to_owned()),
        },
        Party {
            name: "नमूना ट्रेडर्स प्राइवेट लिमिटेड (Sample Traders Pvt Ltd)".to_owned(),
            lines: vec![
                "12, Sample Road".to_owned(),
                place(language),
                "Contact: Riya Sharma (रिया शर्मा)".to_owned(),
                "Gulf office: مكتب دبي، شارع الشيخ زايد 12".to_owned(),
            ],
            tax_id: Some("16AAAAA0000A1Z0 (sample)".to_owned()),
        },
    )
}

fn lines() -> Vec<Line> {
    vec![
        line(
            "Business website",
            "<p><strong>Design</strong> <em>and</em> development (वेबसाइट डिज़ाइन और विकास):</p>\
             <ul><li><p>Up to ten pages in English, Hindi and Arabic</p></li><li><p>Launch, \
             <u>with a check of every page on phones and computers before it goes \
             online</u></p></li></ul>",
            100,
            Unit::Fixed,
            12_000_000,
        ),
        line(
            "Arabic language mobile app for Android",
            "<p>تطبيق جوال <strong>باللغة العربية</strong> لنظام أندرويد</p><ol><li><p>التصميم</p>\
             </li><li><p>النشر</p></li></ol>",
            100,
            Unit::Fixed,
            9_000_000,
        ),
        line(
            "SEO and hosting support",
            "एसईओ और होस्टिंग सहायता",
            150,
            Unit::Month,
            2_000_000,
        ),
    ]
}

fn sample(language: Language) -> Quotation {
    let (company, client) = parties(language);
    let lines = lines();
    let subtotal: i64 = lines.iter().map(|line| line.amount).sum();
    let discount = 1_000_000;
    let taxable = subtotal - discount;
    let tax = money::tax(taxable, 1800);
    let taxes = vec![
        Tax {
            kind: TaxKind::Cgst,
            rate_bp: 900,
            amount: tax / 2,
        },
        Tax {
            kind: TaxKind::Sgst,
            rate_bp: 900,
            amount: tax - tax / 2,
        },
    ];
    let advance = taxable * 4 / 10;
    Quotation {
        language,
        number: Some("Q-0001".to_owned()),
        draft: true,
        date: NaiveDate::from_ymd_opt(2026, 12, 19).expect("date"),
        valid_until: NaiveDate::from_ymd_opt(2027, 1, 18).expect("date"),
        subject: "Website and Arabic mobile app (नमूना कोटेशन / عرض سعر نموذجي)".to_owned(),
        currency: "INR".to_owned(),
        logo: Some("logo.png"),
        company,
        client,
        lines,
        subtotal,
        discount,
        taxes,
        sample_tax: true,
        total: taxable + tax,
        stages: vec![
            Stage {
                name: "Advance (अग्रिम)".to_owned(),
                due: Due::Acceptance,
                amount: advance,
                tax: money::tax(advance, 1800),
            },
            Stage {
                name: "Delivery of the website and app".to_owned(),
                due: Due::On(NaiveDate::from_ymd_opt(2027, 2, 15).expect("date")),
                amount: taxable - advance,
                tax: money::tax(taxable - advance, 1800),
            },
        ],
        sections: vec![Section {
            heading: "Scope".to_owned(),
            body: "<p>A business website and an Arabic Android app, with <strong>three rounds \
                   of changes</strong>:</p><ul><li>Design and build</li><li>Launch and \
                   handover</li></ul><p><u>Work that is not in this list is quoted apart, \
                   and starts only after the client accepts that quotation in writing or by \
                   its link</u>. <u>सूची से बाहर का काम अलग कोटेशन पर होगा</u>. <u>العمل خارج \
                   هذه القائمة له عرض سعر منفصل</u>.</p>"
                .to_owned(),
        }],
        terms: "<ol><li>Prices are valid until the date above.</li><li>Work starts after the \
                advance is received.</li><li>Special characters print as text: \\input{x} \
                $5 &amp; 10% #1 ~ ^ _ { } [ ] * -- \"quotes\"</li></ol>"
            .to_owned(),
        bank: vec![
            "Sample Bank (sample), account ending 1234".to_owned(),
            "IFSC SAMP0001234".to_owned(),
        ],
        registrations: vec![
            "GSTIN 16BIHPH4252H1ZE · Udyam UDYAM-TR-02-0007126".to_owned(),
            "ISO 9001:2015 E20240913795".to_owned(),
        ],
        signature: Some(Signature {
            name: "Akash Hossain".to_owned(),
            role: "Proprietor".to_owned(),
            image: None,
        }),
        preview: vec![Language::Hi, Language::Ar],
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt().init();
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "quotation-sample.pdf".to_owned());
    let language = std::env::args()
        .nth(2)
        .and_then(|code| Language::from_code(&code))
        .unwrap_or(Language::En);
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
    let logo = Image::new("logo.png", "logo.jpg", DEFAULT_LOGO.to_vec());
    let pdf = pdf::compile(&settings, sample(language).document(), vec![logo]).await?;
    std::fs::write(&out, &pdf)?;
    println!(
        "{out}: {} bytes in {} ms",
        pdf.len(),
        started.elapsed().as_millis()
    );
    Ok(())
}
