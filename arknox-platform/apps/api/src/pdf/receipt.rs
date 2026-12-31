//! The payment receipt, laid out as an invoice.
//!
//! Logo and title, seller and billing blocks, a meta block with a verification code, a ruled
//! line table with tax columns and a total row, the amount in words, the signature and short
//! notes.
//!
//! One layout serves receipts, tax invoices and credit notes ([`Kind`]); only receipts are
//! issued so far. Tax lines are printed as a sample until the tax rules are settled
//! (`projects-billing.md`).

use chrono::NaiveDate;

use super::{
    labels::{Labels, Language},
    latex::Document,
    qr,
    quotation::Party,
    words, PREAMBLE,
};
use crate::money;

/// Where customers write with questions about a document.
pub const SUPPORT_EMAIL: &str = "support@arknox.in";

/// What the document is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Receipt,
    TaxInvoice,
    CreditNote,
}

/// How the tax is named in the table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaxMode {
    CgstSgst,
    Igst,
    None,
}

/// Where the supply is made, printed for a client in India.
#[derive(Debug, Clone)]
pub struct Supply {
    pub place: String,
    /// The GST state code.
    pub code: String,
}

/// One bill the payment covered: before tax, and its tax.
#[derive(Debug, Clone)]
pub struct Line {
    pub title: String,
    /// The service code, printed under the title when set.
    pub sac: String,
    pub amount: i64,
    pub tax: i64,
}

#[derive(Debug, Clone)]
pub struct Receipt {
    pub kind: Kind,
    pub language: Language,
    pub number: String,
    pub date: NaiveDate,
    pub due: Option<NaiveDate>,
    pub currency: String,
    /// The logo's name in the compile folder.
    pub logo: Option<&'static str>,
    /// The signature's name in the compile folder.
    pub signature: Option<&'static str>,
    pub company: Party,
    pub client: Party,
    pub supply: Option<Supply>,
    pub project: String,
    pub lines: Vec<Line>,
    pub tax_rate_bp: i32,
    pub tax_mode: TaxMode,
    /// How it was paid, in the document's language.
    pub method: String,
    pub reference: Option<String>,
    /// Money the payment brought beyond its bills, kept in the balance.
    pub extra: Option<(String, i64)>,
    /// What the gateway or bank charged, when not in the project's currency.
    pub charged: Option<(String, i64)>,
    pub reversed_on: Option<NaiveDate>,
    /// The public page that confirms the document; printed as a QR code.
    pub verify_url: Option<String>,
}

fn rate(rate_bp: i32) -> String {
    let whole = rate_bp / 100;
    let fraction = rate_bp % 100;
    if fraction == 0 {
        format!("{whole}%")
    } else {
        let fraction = format!("{fraction:02}");
        format!("{whole}.{}%", fraction.trim_end_matches('0'))
    }
}

fn filled(text: &str, name: &str, value: &str) -> String {
    text.replace(&format!("{{{name}}}"), value)
}

fn day(value: NaiveDate) -> String {
    value.format("%Y-%m-%d").to_string()
}

impl Receipt {
    fn money(&self, amount: i64) -> String {
        format!(
            "{} {}",
            self.currency,
            money::grouped(amount, &self.currency)
        )
    }

    fn plain(&self, amount: i64) -> String {
        money::grouped(amount, &self.currency)
    }

    fn total(&self) -> i64 {
        self.lines
            .iter()
            .map(|line| line.amount.saturating_add(line.tax))
            .sum()
    }

    fn title<'a>(&self, labels: &'a Labels) -> &'a str {
        match self.kind {
            Kind::Receipt => &labels.receipt,
            Kind::TaxInvoice => &labels.tax_invoice,
            Kind::CreditNote => &labels.credit_note,
        }
    }

    fn number_label<'a>(&self, labels: &'a Labels) -> &'a str {
        match self.kind {
            Kind::Receipt => &labels.receipt_number,
            Kind::TaxInvoice => &labels.invoice_number,
            Kind::CreditNote => &labels.credit_note_number,
        }
    }

    fn tax_type(&self, labels: &Labels) -> String {
        match self.tax_mode {
            TaxMode::CgstSgst => "CGST+SGST".to_owned(),
            TaxMode::Igst => "IGST".to_owned(),
            TaxMode::None => labels.tax_none.clone(),
        }
    }

    /// The whole LaTeX source.
    #[must_use]
    pub fn document(&self) -> Document {
        let labels = self.language.labels();
        let mut doc = Document::new();
        doc.markup(PREAMBLE);
        doc.markup("\\begin{document}\n");
        if self.language.rtl() {
            doc.begin_rtl();
            doc.markup("\\renewcommand\\ArknoxEnd{\\raggedright}");
        }
        self.header(&mut doc, labels);
        self.parties(&mut doc, labels);
        self.meta(&mut doc, labels);
        self.lines(&mut doc, labels);
        self.totals(&mut doc, labels);
        self.words_and_signature(&mut doc, labels);
        self.notes(&mut doc, labels);
        if self.language.rtl() {
            doc.end_rtl();
        }
        doc.markup("\\end{document}\n");
        doc
    }

    fn header(&self, doc: &mut Document, labels: &Labels) {
        doc.markup("\\begin{minipage}[t]{0.5\\textwidth}\\vspace{0pt}");
        match self.logo {
            Some("logo.jpg") => {
                doc.markup("\\includegraphics[height=18mm,width=\\linewidth,keepaspectratio]{logo.jpg}\\par");
            }
            Some(_) => {
                doc.markup("\\includegraphics[height=18mm,width=\\linewidth,keepaspectratio]{logo.png}\\par");
            }
            None => {
                doc.markup("{\\LARGE\\bfseries\\color{ArknoxBrand}")
                    .text(&self.company.name)
                    .markup("}\\par");
            }
        }
        doc.markup("\\end{minipage}\\hfill\\begin{minipage}[t]{0.46\\textwidth}\\vspace{0pt}\\ArknoxEnd")
            .markup("{\\Large\\bfseries\\color{ArknoxBrand}")
            .text(&self.title(labels).to_uppercase())
            .markup("}\\par\\vspace{2pt}{\\small\\color{ArknoxMuted}")
            .text(&format!("({})", labels.original_for_recipient))
            .markup("}\\par\\end{minipage}\\par\\vspace{4pt}\\noindent{\\color{ArknoxBrand}\\rule{\\linewidth}{1.2pt}}\\par\\vspace{6pt}\n");
    }

    fn party(doc: &mut Document, labels: &Labels, heading: &str, party: &Party) {
        doc.markup("{\\small\\bfseries\\color{ArknoxBrand}")
            .text(&heading.to_uppercase())
            .markup("}\\par\\vspace{1pt}\\textbf{")
            .text(&party.name)
            .markup("}");
        for line in party.lines.iter().filter(|line| !line.trim().is_empty()) {
            doc.markup("\\leavevmode\\newline{}").text(line);
        }
        if let Some(tax_id) = party.tax_id.as_ref().filter(|id| !id.is_empty()) {
            doc.markup("\\leavevmode\\newline{}")
                .text(&labels.tax_id)
                .markup(": ")
                .text(tax_id);
        }
    }

    fn parties(&self, doc: &mut Document, labels: &Labels) {
        doc.markup("\\noindent\\begin{minipage}[t]{0.48\\textwidth}\\vspace{0pt}");
        Self::party(doc, labels, &labels.sold_by, &self.company);
        doc.markup("\\end{minipage}\\hfill\\begin{minipage}[t]{0.48\\textwidth}\\vspace{0pt}");
        Self::party(doc, labels, &labels.billing_address, &self.client);
        if let Some(supply) = &self.supply {
            doc.markup("\\leavevmode\\newline{}\\textbf{")
                .text(&labels.place_of_supply)
                .markup(":} ")
                .text(&supply.place);
            if !supply.code.is_empty() {
                doc.markup("\\leavevmode\\newline{}\\textbf{")
                    .text(&labels.state_code)
                    .markup(":} ")
                    .text(&supply.code);
            }
        }
        doc.markup("\\end{minipage}\\par\\vspace{8pt}\n");
    }

    fn meta_row(doc: &mut Document, label: &str, value: &str) {
        doc.markup("\\textbf{")
            .text(label)
            .markup("} & ")
            .text(value)
            .markup("\\\\\n");
    }

    fn meta(&self, doc: &mut Document, labels: &Labels) {
        let verify = self.verify_url.as_deref().and_then(qr::picture);
        doc.markup(if verify.is_some() {
            "\\noindent\\begin{minipage}[t]{0.70\\textwidth}\\vspace{0pt}"
        } else {
            "\\noindent\\begin{minipage}[t]{\\textwidth}\\vspace{0pt}"
        });
        doc.markup("\\renewcommand{\\arraystretch}{1.15}\\begin{tabular}{@{}l@{\\hspace{10pt}}L{0.42\\textwidth}@{}}\n");
        Self::meta_row(doc, &labels.project, &self.project);
        Self::meta_row(doc, self.number_label(labels), &self.number);
        let date_label = if self.kind == Kind::Receipt {
            &labels.paid_on
        } else {
            &labels.date
        };
        Self::meta_row(doc, date_label, &day(self.date));
        if let Some(due) = self.due {
            Self::meta_row(doc, &labels.due_date, &day(due));
        }
        Self::meta_row(doc, &labels.method, &self.method);
        if let Some(reference) = self.reference.as_ref().filter(|text| !text.is_empty()) {
            Self::meta_row(doc, &labels.reference, reference);
        }
        doc.markup("\\end{tabular}\\end{minipage}");
        if let Some(picture) = verify {
            doc.markup("\\hfill\\begin{minipage}[t]{0.26\\textwidth}\\vspace{0pt}\\centering\\LR{")
                .drawn(&picture)
                .markup("}\\par{\\scriptsize\\color{ArknoxMuted}")
                .text(&labels.scan_to_verify)
                .markup("}\\end{minipage}");
        }
        doc.markup("\\par\\vspace{8pt}\n");
    }

    fn lines(&self, doc: &mut Document, labels: &Labels) {
        doc.markup("{\\small\\color{ArknoxMuted}")
            .text(&filled(&labels.all_amounts_in, "currency", &self.currency))
            .markup("}\\par\\vspace{2pt}\n");
        doc.markup("{\\setlength{\\tabcolsep}{2.5pt}\\renewcommand{\\arraystretch}{1.25}\\scriptsize\n")
            .markup("\\begin{longtable}{|R{5mm}|L{\\dimexpr\\linewidth-117mm-50pt-11\\arrayrulewidth\\relax}|R{18mm}|R{13mm}|R{6mm}|R{18mm}|R{8mm}|R{14mm}|R{16mm}|R{19mm}|}\\hline\n");
        let heads = [
            &labels.sl_no,
            &labels.description,
            &labels.unit_price,
            &labels.discount,
            &labels.quantity,
            &labels.net_amount,
            &labels.tax_rate,
            &labels.tax_type,
            &labels.tax_amount,
            &labels.total,
        ];
        doc.markup("\\rowcolor{ArknoxShade}");
        for (index, head) in heads.into_iter().enumerate() {
            if index > 0 {
                doc.markup(" & ");
            }
            doc.markup("\\textbf{").text(head).markup("}");
        }
        doc.markup("\\\\\\hline\\endhead\n");
        for (index, line) in self.lines.iter().enumerate() {
            doc.text(&(index + 1).to_string())
                .markup(" & ")
                .text(&line.title);
            if !line.sac.is_empty() {
                doc.markup("\\leavevmode\\newline{}{\\color{ArknoxMuted}")
                    .text(&format!("{}: {}", labels.sac, line.sac))
                    .markup("}");
            }
            doc.markup(" & ")
                .text(&self.plain(line.amount))
                .markup(" & ")
                .text(&self.plain(0))
                .markup(" & 1 & ")
                .text(&self.plain(line.amount))
                .markup(" & ")
                .text(&rate(self.tax_rate_bp))
                .markup(" & ")
                .text(&self.tax_type(labels))
                .markup(" & ")
                .text(&self.plain(line.tax))
                .markup(" & ")
                .text(&self.plain(line.amount.saturating_add(line.tax)))
                .markup("\\\\\\hline\n");
        }
        let before: i64 = self.lines.iter().map(|line| line.amount).sum();
        let tax: i64 = self.lines.iter().map(|line| line.tax).sum();
        doc.markup(if self.language.rtl() {
            "\\rowcolor{ArknoxShade}\\multicolumn{5}{|r|}{\\textbf{"
        } else {
            "\\rowcolor{ArknoxShade}\\multicolumn{5}{|l|}{\\textbf{"
        })
        .text(&labels.total.to_uppercase())
        .markup("}} & \\textbf{")
        .text(&self.plain(before))
        .markup("} & \\multicolumn{2}{r|}{} & \\textbf{")
        .text(&self.plain(tax))
        .markup("} & \\textbf{")
        .text(&self.plain(before.saturating_add(tax)))
        .markup("}\\\\\\hline\n\\end{longtable}}\\vspace{-8pt}\n");
    }

    fn totals(&self, doc: &mut Document, labels: &Labels) {
        let tax: i64 = self.lines.iter().map(|line| line.tax).sum();
        if self.tax_mode == TaxMode::CgstSgst && tax > 0 {
            let half = self.tax_rate_bp / 2;
            doc.markup("{\\scriptsize\\color{ArknoxMuted}")
                .text(&format!(
                    "CGST {} {}  |  SGST {} {}",
                    rate(half),
                    self.money(tax / 2),
                    rate(self.tax_rate_bp - half),
                    self.money(tax - tax / 2)
                ))
                .markup("}\\par\\vspace{4pt}\n");
        }
        doc.markup("\\hfill\\begin{tabular}{|l|r|}\\hline\n\\rowcolor{ArknoxShade}\\textbf{")
            .text(&labels.received)
            .markup("} & \\textbf{")
            .text(&self.money(self.total()))
            .markup("}\\\\\\hline\n");
        if let Some((currency, amount)) = &self.extra {
            doc.text(&labels.added_to_balance)
                .markup(" & ")
                .text(&format!("{currency} {}", money::grouped(*amount, currency)))
                .markup("\\\\\\hline\n");
        }
        if let Some((currency, amount)) = &self.charged {
            doc.text(&labels.charged)
                .markup(" & ")
                .text(&format!("{currency} {}", money::grouped(*amount, currency)))
                .markup("\\\\\\hline\n");
        }
        doc.markup("\\end{tabular}\\par\\vspace{8pt}\n");
    }

    fn words_and_signature(&self, doc: &mut Document, labels: &Labels) {
        doc.markup("\\noindent\\begin{tabular}{|p{\\dimexpr\\linewidth-2\\tabcolsep-2\\arrayrulewidth\\relax}|}\\hline\n\\textbf{")
            .text(&labels.amount_in_words)
            .markup(":} ")
            .text(&words::amount(self.total(), &self.currency))
            .markup("\\\\\\hline\n\\hfill\\begin{minipage}[t]{0.42\\linewidth}\\centering\\textbf{")
            .text(&labels.for_company)
            .markup(" ")
            .text(&self.company.name)
            .markup("}\\par\\vspace{2pt}");
        match self.signature {
            Some("signature.jpg") => {
                doc.markup("\\includegraphics[height=13mm,width=\\linewidth,keepaspectratio]{signature.jpg}\\par");
            }
            Some(_) => {
                doc.markup("\\includegraphics[height=13mm,width=\\linewidth,keepaspectratio]{signature.png}\\par");
            }
            None => {
                doc.markup("\\vspace{12mm}\\par");
            }
        }
        doc.markup("\\vspace{2pt}\\textbf{")
            .text(&labels.authorized_signatory)
            .markup("}\\end{minipage}\\\\\\hline\n\\end{tabular}\\par\\vspace{6pt}\n{\\small ")
            .text(&labels.reverse_charge)
            .markup("}\\par\\vspace{4pt}\n");
    }

    fn notes(&self, doc: &mut Document, labels: &Labels) {
        if let Some(date) = self.reversed_on {
            doc.markup("{\\bfseries\\color{ArknoxBrand}")
                .text(&filled(&labels.reversed_on, "date", &day(date)))
                .markup("}\\par\\vspace{4pt}\n");
        }
        doc.markup("{\\small\\color{ArknoxMuted}");
        if self.kind == Kind::Receipt {
            doc.text(&labels.receipt_note).markup(" ");
        }
        doc.text(&labels.sample_tax_note).markup("}\\par\n");
        doc.markup("{\\small\\color{ArknoxMuted}");
        if self.kind != Kind::TaxInvoice {
            doc.text(&labels.no_payment_due).markup(" ");
        }
        doc.text(&filled(&labels.support_note, "email", SUPPORT_EMAIL))
            .markup("}\\par\n");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(language: Language, kind: Kind, mode: TaxMode, url: Option<&str>) -> Receipt {
        let party = |name: &str| Party {
            name: name.to_owned(),
            lines: vec!["1 Sample Road".to_owned()],
            tax_id: None,
        };
        Receipt {
            kind,
            language,
            number: "RCT-00001".to_owned(),
            date: NaiveDate::from_ymd_opt(2026, 12, 19).unwrap(),
            due: None,
            currency: "INR".to_owned(),
            logo: Some("logo.png"),
            signature: Some("signature.png"),
            company: party("Sample Studio"),
            client: party("Sample Client"),
            supply: Some(Supply {
                place: "Tripura".to_owned(),
                code: "16".to_owned(),
            }),
            project: "Site".to_owned(),
            lines: vec![Line {
                title: "Design".to_owned(),
                sac: "998314".to_owned(),
                amount: 1_000_000,
                tax: 180_000,
            }],
            tax_rate_bp: 1800,
            tax_mode: mode,
            method: "Cash".to_owned(),
            reference: Some("ref-1".to_owned()),
            extra: None,
            charged: None,
            reversed_on: None,
            verify_url: url.map(str::to_owned),
        }
    }

    fn source(receipt: &Receipt) -> String {
        receipt.document().finish().unwrap()
    }

    #[test]
    fn rates_read_as_people_write_them() {
        assert_eq!(rate(1800), "18%");
        assert_eq!(rate(750), "7.5%");
    }

    #[test]
    fn the_invoice_layout_prints_each_block() {
        let text = source(&sample(
            Language::En,
            Kind::Receipt,
            TaxMode::CgstSgst,
            Some("https://panel.example.org/verify/receipt/p"),
        ));
        for printed in [
            "PAYMENT RECEIPT",
            "Original for Recipient",
            "SOLD BY",
            "BILLING ADDRESS",
            "Place of supply",
            "State/UT code",
            "Receipt number",
            "Sl. no.",
            "CGST+SGST",
            "SAC: 998314",
            "TOTAL",
            "11,800.00",
            "Eleven Thousand Eight Hundred Rupees Only",
            "reverse charge",
            "Authorized Signatory",
            "signature.png",
            "\\begin{picture}",
            "support@arknox.in",
            "not a tax invoice",
        ] {
            assert!(text.contains(printed), "{printed}");
        }
    }

    #[test]
    fn the_title_and_notes_follow_the_kind() {
        let invoice = source(&sample(Language::En, Kind::TaxInvoice, TaxMode::Igst, None));
        assert!(invoice.contains("TAX INVOICE") && invoice.contains("Invoice number"));
        assert!(invoice.contains("IGST"));
        assert!(!invoice.contains("not a tax invoice") && !invoice.contains("No payment is due"));
        let credit = source(&sample(Language::En, Kind::CreditNote, TaxMode::None, None));
        assert!(credit.contains("CREDIT NOTE") && credit.contains("Credit note number"));
        assert!(credit.contains("None") && credit.contains("No payment is due"));
    }

    #[test]
    fn no_verification_code_without_a_url() {
        let text = source(&sample(Language::En, Kind::Receipt, TaxMode::Igst, None));
        assert!(!text.contains("\\begin{picture}") && !text.contains("Scan to verify"));
    }

    #[test]
    fn every_language_and_kind_compiles_to_source() {
        for language in Language::ALL {
            for kind in [Kind::Receipt, Kind::TaxInvoice, Kind::CreditNote] {
                let receipt = sample(
                    language,
                    kind,
                    TaxMode::CgstSgst,
                    Some("https://a.example/v"),
                );
                assert!(receipt.document().finish().is_ok());
            }
        }
    }

    #[test]
    fn right_to_left_documents_flip_the_end_alignment() {
        let arabic = source(&sample(Language::Ar, Kind::Receipt, TaxMode::Igst, None));
        assert!(arabic.contains("\\renewcommand\\ArknoxEnd{\\raggedright}"));
        let english = source(&sample(Language::En, Kind::Receipt, TaxMode::Igst, None));
        assert!(!english.contains("renewcommand\\ArknoxEnd"));
    }

    #[test]
    fn the_signature_carries_no_name() {
        let text = source(&sample(Language::En, Kind::Receipt, TaxMode::Igst, None));
        assert!(text.contains("For Sample Studio"));
        assert!(!text.contains("Proprietor"));
    }
}
