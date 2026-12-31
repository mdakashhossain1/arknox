//! Writes the sample quotation PDF the user approves before quotations are built (build
//! step 1 in `docs/specs/sales-backend.md`). The company, client,
//! items and bank are made up.
//!
//! ```sh
//! PDF_FONTS_DIR=/usr/share/fonts/truetype/noto TECTONIC=tectonic \
//!   cargo run --example quotation_sample -- quotation-sample.pdf en
//! ```
//! The second argument is the document language: `en` (the default), `hi` or `ar`. A third
//! argument writes a sample receipt instead: `receipt` for a client in India, `receipt-export`
//! for one abroad, paid in US dollars.
//! `TECTONIC_BUNDLE` picks another bundle, such as a local folder of TeX files;
//! `TECTONIC_OFFLINE` forbids downloads once the cache is warm.
//!
//! `--source <folder> <language>` writes the LaTeX source with its fonts and logo into a folder
//! instead; the image build warms Tectonic's cache with it.

use std::path::PathBuf;

use arknox_api::{
    money,
    pdf::{
        self,
        labels::Language,
        places,
        quotation::{Due, Line, Party, Quotation, Section, Signature, Stage, Tax, TaxKind, Unit},
        receipt::{self, Kind, Receipt, Supply, TaxMode},
        Image, PdfSettings, DEFAULT_LOGO, DEFAULT_SIGNATURE,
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
            name: "Sample Studio".to_owned(),
            lines: vec![
                "Sample Owner (proprietor)".to_owned(),
                place(language),
                "hello@studio.example · +91 90000 00000".to_owned(),
            ],
            tax_id: Some("GSTIN 16AAAAA0000A1Z5".to_owned()),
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
            "GSTIN 16AAAAA0000A1Z5 · Udyam UDYAM-TR-00-0000000".to_owned(),
            "ISO 9001:2015 ISO-0000001".to_owned(),
        ],
        signature: Some(Signature {
            name: "Sample Owner".to_owned(),
            role: "Proprietor".to_owned(),
            image: None,
        }),
        preview: vec![Language::Hi, Language::Ar],
    }
}

fn receipt_sample(language: Language, export: bool) -> Receipt {
    let (company, mut client) = parties(language);
    let (currency, rate_bp, tax_mode, supply) = if export {
        "Sample Trading LLC (Dubai)".clone_into(&mut client.name);
        client.lines = vec![
            "Office 12, Sample Tower, Sheikh Zayed Road".to_owned(),
            places::joined(language, &["Dubai", places::country(language, "AE")]),
        ];
        client.tax_id = None;
        ("USD", 0, TaxMode::None, None)
    } else {
        let supply = Supply {
            place: places::state(language, "16")
                .unwrap_or("Tripura")
                .to_owned(),
            code: "16".to_owned(),
        };
        ("INR", 1800, TaxMode::CgstSgst, Some(supply))
    };
    let amounts = [
        (12_000_000, "Design and build, first stage"),
        (4_505_050, "Hosting for 12 months (पहला वर्ष / السنة الأولى)"),
    ];
    Receipt {
        kind: Kind::Receipt,
        language,
        number: "RCT-00042".to_owned(),
        date: NaiveDate::from_ymd_opt(2026, 12, 19).expect("date"),
        due: None,
        currency: currency.to_owned(),
        logo: Some("logo.png"),
        signature: Some("signature.png"),
        company,
        client,
        supply,
        project: "Website and Arabic mobile app (नमूना / نموذجي)".to_owned(),
        lines: amounts
            .iter()
            .map(|(amount, title)| receipt::Line {
                title: (*title).to_owned(),
                sac: "998314".to_owned(),
                amount: *amount,
                tax: money::tax(*amount, rate_bp),
            })
            .collect(),
        tax_rate_bp: rate_bp,
        tax_mode,
        method: "Bank transfer".to_owned(),
        reference: Some("pay_SAMPLE0000000001".to_owned()),
        extra: None,
        charged: None,
        reversed_on: None,
        verify_url: Some(
            "https://panel.example.org/verify/receipt/3f2b8c1e-5a47-4d7e-9c36-2b1f0a8d6e54"
                .to_owned(),
        ),
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt().init();
    let mut arguments: Vec<String> = std::env::args().skip(1).collect();
    let source = arguments
        .first()
        .is_some_and(|argument| argument == "--source");
    if source {
        arguments.remove(0);
    }
    let out = arguments
        .first()
        .cloned()
        .unwrap_or_else(|| "quotation-sample.pdf".to_owned());
    let language = arguments
        .get(1)
        .and_then(|code| Language::from_code(code))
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
    let logo = Image::new("logo.png", "logo.jpg", DEFAULT_LOGO.to_vec());
    let signature = Image::new("signature.png", "signature.jpg", DEFAULT_SIGNATURE.to_vec());
    let document = match arguments.get(2).map(String::as_str) {
        Some("receipt") => receipt_sample(language, false).document(),
        Some("receipt-export") => receipt_sample(language, true).document(),
        _ => sample(language).document(),
    };
    let logo = vec![logo, signature];
    if source {
        pdf::write_source(&settings.fonts_dir, &PathBuf::from(out), document, &logo)?;
        return Ok(());
    }
    let started = std::time::Instant::now();
    let pdf = pdf::compile(&settings, document, logo).await?;
    std::fs::write(&out, &pdf)?;
    println!(
        "{out}: {} bytes in {} ms",
        pdf.len(),
        started.elapsed().as_millis()
    );
    Ok(())
}
