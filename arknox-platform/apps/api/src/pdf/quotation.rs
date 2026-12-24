//! The quotation document in the house style of the packages file.
//!
//! Logo and title box, ruled grid tables with a repeated header, terms and centred page
//! numbers. Totals are worked out by the caller; this only lays them out.

use chrono::NaiveDate;

use super::{
    labels::{Labels, Language},
    latex::Document,
    rich, PREAMBLE,
};
use crate::{money, rich_text};

#[derive(Debug, Clone, Default)]
pub struct Party {
    pub name: String,
    /// Address and contact lines, as entered.
    pub lines: Vec<String>,
    pub tax_id: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    Fixed,
    Hour,
    Day,
    Month,
}

#[derive(Debug, Clone)]
pub struct Line {
    pub name: String,
    /// Under the name: rich text from the editor, or plain text in older quotations.
    pub details: String,
    /// The service code, printed when set.
    pub sac: String,
    /// Hundredths: 150 is 1.5.
    pub quantity: i64,
    pub unit: Unit,
    pub unit_price: i64,
    pub amount: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaxKind {
    Cgst,
    Sgst,
    Igst,
}

impl TaxKind {
    /// Tax names are codes and stay the same in every language.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Cgst => "CGST",
            Self::Sgst => "SGST",
            Self::Igst => "IGST",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Tax {
    pub kind: TaxKind,
    pub rate_bp: i32,
    pub amount: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Due {
    Acceptance,
    Milestone,
    On(NaiveDate),
}

#[derive(Debug, Clone)]
pub struct Stage {
    pub name: String,
    pub due: Due,
    /// Before tax.
    pub amount: i64,
    /// As billing will charge it with the stage.
    pub tax: i64,
}

#[derive(Debug, Clone)]
pub struct Section {
    pub heading: String,
    /// Rich text from the editor.
    pub body: String,
}

#[derive(Debug, Clone)]
pub struct Signature {
    pub name: String,
    pub role: String,
    /// The image's name in the compile folder.
    pub image: Option<&'static str>,
}

#[derive(Debug, Clone)]
pub struct Quotation {
    pub language: Language,
    /// Empty until issued; a draft carries the stamp.
    pub number: Option<String>,
    pub draft: bool,
    pub date: NaiveDate,
    pub valid_until: NaiveDate,
    pub subject: String,
    pub currency: String,
    /// The logo's name in the compile folder.
    pub logo: Option<&'static str>,
    pub company: Party,
    pub client: Party,
    pub lines: Vec<Line>,
    pub subtotal: i64,
    pub discount: i64,
    pub taxes: Vec<Tax>,
    /// Tax lines are marked as a sample while the tax rules are not settled.
    pub sample_tax: bool,
    pub total: i64,
    pub stages: Vec<Stage>,
    pub sections: Vec<Section>,
    /// Rich text.
    pub terms: String,
    pub bank: Vec<String>,
    pub registrations: Vec<String>,
    pub signature: Option<Signature>,
    /// Extra pages repeating the totals with these languages' labels.
    pub preview: Vec<Language>,
}

fn quantity(hundredths: i64) -> String {
    let sign = if hundredths < 0 { "-" } else { "" };
    let absolute = hundredths.unsigned_abs();
    let fraction = absolute % 100;
    if fraction == 0 {
        format!("{sign}{}", absolute / 100)
    } else {
        let fraction = format!("{fraction:02}");
        format!(
            "{sign}{}.{}",
            absolute / 100,
            fraction.trim_end_matches('0')
        )
    }
}

fn rate(rate_bp: i32) -> String {
    format!("{}%", quantity(i64::from(rate_bp)))
}

fn date(value: NaiveDate) -> String {
    value.format("%Y-%m-%d").to_string()
}

const fn unit_label(labels: &Labels, unit: Unit) -> &String {
    match unit {
        Unit::Fixed => &labels.unit_fixed,
        Unit::Hour => &labels.unit_hour,
        Unit::Day => &labels.unit_day,
        Unit::Month => &labels.unit_month,
    }
}

impl Quotation {
    fn money(&self, amount: i64) -> String {
        format!(
            "{} {}",
            self.currency,
            money::grouped(amount, &self.currency)
        )
    }

    fn headline_total(&self) -> String {
        money::shown(self.total, &self.currency)
    }

    fn tax_name(&self, labels: &Labels, tax: &Tax) -> String {
        let name = format!("{} {}", tax.kind.code(), rate(tax.rate_bp));
        if self.sample_tax {
            format!("{name} ({})", labels.sample)
        } else {
            name
        }
    }

    /// The whole LaTeX source.
    #[must_use]
    pub fn document(&self) -> Document {
        let labels = self.language.labels();
        let mut doc = Document::new();
        doc.markup(PREAMBLE);
        if self.draft {
            doc.markup("\\ArknoxStamp{")
                .text(&labels.draft)
                .markup("}\n");
        }
        doc.markup("\\begin{document}\n");
        if self.language.rtl() {
            doc.begin_rtl();
        }
        self.header(&mut doc, labels);
        self.parties(&mut doc, labels);
        self.items(&mut doc, labels);
        self.totals(&mut doc, labels);
        self.schedule(&mut doc, labels);
        self.sections(&mut doc);
        self.terms(&mut doc, labels);
        self.footer(&mut doc, labels);
        if self.language.rtl() {
            doc.end_rtl();
        }
        for language in &self.preview {
            self.preview_page(&mut doc, *language);
        }
        doc.markup("\\end{document}\n");
        doc
    }

    fn header(&self, doc: &mut Document, labels: &Labels) {
        doc.markup("\\begin{minipage}[t]{0.56\\textwidth}\\vspace{0pt}");
        match self.logo {
            Some("logo.jpg") => {
                doc.markup("\\includegraphics[height=20mm,width=\\linewidth,keepaspectratio]{logo.jpg}\\par\\vspace{3pt}");
            }
            Some(_) => {
                doc.markup("\\includegraphics[height=20mm,width=\\linewidth,keepaspectratio]{logo.png}\\par\\vspace{3pt}");
            }
            None => {
                doc.markup("{\\LARGE\\bfseries\\color{ArknoxBrand}")
                    .text(&self.company.name)
                    .markup("}\\par\\vspace{2pt}");
            }
        }
        doc.markup("{\\small\\color{ArknoxMuted}");
        let registrations = self
            .registrations
            .iter()
            .filter(|line| !line.trim().is_empty());
        for (index, line) in registrations.enumerate() {
            if index > 0 {
                doc.markup("\\leavevmode\\newline{}");
            }
            doc.text(line);
        }
        doc.markup("}\\end{minipage}\\hfill\\begin{minipage}[t]{0.40\\textwidth}\\vspace{0pt}")
            .markup("\\setlength{\\fboxsep}{0pt}\\fcolorbox{ArknoxBrand}{ArknoxShade}{\\begin{tabular}{@{\\hspace{8pt}}L{\\dimexpr\\linewidth-18pt\\relax}@{\\hspace{8pt}}}")
            .markup("{\\Large\\bfseries\\color{ArknoxBrand}")
            .text(&labels.quotation.to_uppercase())
            .markup("}\\\\\n");
        if let Some(number) = &self.number {
            doc.text(&labels.number)
                .markup(" \\textbf{")
                .text(number)
                .markup("}\\\\\n");
        }
        doc.text(&labels.date)
            .markup(": ")
            .text(&date(self.date))
            .markup("\\\\\n")
            .text(&labels.valid_until)
            .markup(": ")
            .text(&date(self.valid_until))
            .markup("\\\\\n{\\large\\bfseries ")
            .text(&labels.total)
            .markup(" ")
            .text(&self.headline_total())
            .markup("}\\\\[2pt]\n\\end{tabular}}\\end{minipage}\\par\\vspace{10pt}\n");
    }

    fn party(doc: &mut Document, labels: &Labels, party: &Party) {
        doc.markup("\\textbf{").text(&party.name).markup("}");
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
        doc.markup("\\begin{longtable}{|L{0.455\\textwidth}|L{0.455\\textwidth}|}\\hline\n\\rowcolor{ArknoxShade}\\textbf{")
            .text(&labels.from)
            .markup("} & \\textbf{")
            .text(&labels.bill_to)
            .markup("}\\\\\\hline\n");
        Self::party(doc, labels, &self.company);
        doc.markup(" & ");
        Self::party(doc, labels, &self.client);
        doc.markup("\\\\\\hline\n\\end{longtable}\\vspace{-6pt}\n");
        if !self.subject.is_empty() {
            doc.markup("\\textbf{")
                .text(&labels.subject)
                .markup(":} ")
                .text(&self.subject)
                .markup("\\par\n");
        }
    }

    fn items(&self, doc: &mut Document, labels: &Labels) {
        doc.markup(
            "\\begin{longtable}{|r|L{0.40\\textwidth}|r|L{0.08\\textwidth}|r|r|}\\hline\n\\rowcolor{ArknoxShade}",
        );
        Self::item_header(doc, labels);
        doc.markup("\\endfirsthead\n\\hline\\rowcolor{ArknoxShade}");
        Self::item_header(doc, labels);
        doc.markup("\\endhead\n");
        for (index, line) in self.lines.iter().enumerate() {
            doc.text(&(index + 1).to_string())
                .markup(" & \\textbf{")
                .text(&line.name)
                .markup("}");
            if !line.details.trim().is_empty() {
                doc.markup("\\par{\\small{}");
                if self.language.rtl() {
                    // In a table cell a right-to-left list is indented by its right margin.
                    doc.markup("\\setlist{nosep,leftmargin=0pt,rightmargin=1.4em}");
                }
                if rich_text::is_rich(&line.details) {
                    rich::write(doc, &line.details);
                } else {
                    doc.text(&line.details);
                }
                doc.markup("\\par}");
            }
            if !line.sac.is_empty() {
                doc.markup("\\par{\\small\\color{ArknoxMuted}")
                    // One value, so the code follows its label in right-to-left text too.
                    .text(&format!("{} {}", labels.sac, line.sac))
                    // No paragraph end: the cell would add an empty line after it.
                    .markup("}");
            }
            doc.markup(" & ")
                .text(&quantity(line.quantity))
                .markup(" & ")
                .text(unit_label(labels, line.unit))
                .markup(" & ")
                .text(&money::grouped(line.unit_price, &self.currency))
                .markup(" & ")
                .text(&self.money(line.amount))
                .markup("\\\\\\hline\n");
        }
        doc.markup("\\end{longtable}\n");
    }

    fn item_header(doc: &mut Document, labels: &Labels) {
        doc.markup("\\textbf{")
            .text(&labels.item)
            .markup("} & \\textbf{")
            .text(&labels.description)
            .markup("} & \\textbf{")
            .text(&labels.quantity)
            .markup("} & \\textbf{")
            .text(&labels.unit)
            .markup("} & \\textbf{")
            .text(&labels.unit_price)
            .markup("} & \\textbf{")
            .text(&labels.amount)
            .markup("}\\\\\\hline\n");
    }

    fn totals_table(&self, doc: &mut Document, labels: &Labels) {
        doc.markup("\\begin{tabular}{|L{0.30\\textwidth}|r|}\\hline\n")
            .text(&labels.subtotal)
            .markup(" & ")
            .text(&self.money(self.subtotal))
            .markup("\\\\\\hline\n");
        if self.discount > 0 {
            doc.text(&labels.discount)
                .markup(" & ")
                .text(&format!("-{}", self.money(self.discount)))
                .markup("\\\\\\hline\n");
        }
        for tax in &self.taxes {
            doc.text(&self.tax_name(labels, tax))
                .markup(" & ")
                .text(&self.money(tax.amount))
                .markup("\\\\\\hline\n");
        }
        doc.markup("\\rowcolor{ArknoxShade}\\textbf{")
            .text(&labels.total)
            .markup("} & \\textbf{")
            .text(&self.money(self.total))
            .markup("}\\\\\\hline\n\\end{tabular}");
    }

    fn totals(&self, doc: &mut Document, labels: &Labels) {
        doc.markup("\\begin{flushright}");
        self.totals_table(doc, labels);
        doc.markup("\\end{flushright}\n");
        if self.sample_tax {
            doc.markup("{\\small\\color{ArknoxMuted}")
                .text(&labels.sample_tax_note)
                .markup("}\\par\n");
        }
    }

    fn schedule(&self, doc: &mut Document, labels: &Labels) {
        if self.stages.is_empty() {
            return;
        }
        let tax = if self.sample_tax {
            format!("{} ({})", labels.tax, labels.sample)
        } else {
            labels.tax.clone()
        };
        doc.markup("\\ArknoxHeading{")
            .text(&labels.payment_schedule)
            .markup("}\\begin{longtable}{|r|L{0.36\\textwidth}|L{0.17\\textwidth}|r|r|}\\hline\n\\rowcolor{ArknoxShade}\\textbf{")
            .text(&labels.item)
            .markup("} & \\textbf{")
            .text(&labels.stage)
            .markup("} & \\textbf{")
            .text(&labels.due)
            .markup("} & \\textbf{")
            .text(&labels.amount)
            .markup("} & \\textbf{")
            .text(&tax)
            .markup("}\\\\\\hline\n");
        for (index, stage) in self.stages.iter().enumerate() {
            let due = match stage.due {
                Due::Acceptance => labels.due_acceptance.clone(),
                Due::Milestone => labels.due_milestone.clone(),
                Due::On(day) => date(day),
            };
            doc.text(&(index + 1).to_string())
                .markup(" & ")
                .text(&stage.name)
                .markup(" & ")
                .text(&due)
                .markup(" & ")
                .text(&self.money(stage.amount))
                .markup(" & ")
                .text(&self.money(stage.tax))
                .markup("\\\\\\hline\n");
        }
        doc.markup("\\end{longtable}\n");
        let stage_tax: i64 = self.stages.iter().map(|stage| stage.tax).sum();
        let tax: i64 = self.taxes.iter().map(|tax| tax.amount).sum();
        let scheduled: i64 = self.stages.iter().map(|stage| stage.amount).sum();
        if scheduled == self.subtotal - self.discount && stage_tax != tax {
            doc.markup("{\\small\\color{ArknoxMuted}")
                .text(&labels.stage_tax_note)
                .markup("}\\par\n");
        }
    }

    fn sections(&self, doc: &mut Document) {
        for section in &self.sections {
            doc.markup("\\ArknoxHeading{")
                .text(&section.heading)
                .markup("}");
            rich::write(doc, &section.body);
        }
    }

    /// Not boxed: a box cannot break across pages, and long terms must not be cut off.
    fn terms(&self, doc: &mut Document, labels: &Labels) {
        if self.terms.trim().is_empty() {
            return;
        }
        doc.markup(
            "\\vspace{6pt}{\\color{ArknoxRule}\\hrule}\\vspace{4pt}{\\bfseries\\color{ArknoxBrand}",
        )
        .text(&labels.terms)
        .markup("}\\par\n");
        rich::write(doc, &self.terms);
        doc.markup("\\vspace{4pt}{\\color{ArknoxRule}\\hrule}\\par\n");
    }

    fn footer(&self, doc: &mut Document, labels: &Labels) {
        doc.markup("\\vspace{8pt}\\begin{minipage}[t]{0.58\\textwidth}");
        if !self.bank.is_empty() {
            doc.markup("\\textbf{").text(&labels.bank).markup("}");
            for line in &self.bank {
                doc.markup("\\leavevmode\\newline{}").text(line);
            }
        }
        doc.markup("\\end{minipage}\\hfill\\begin{minipage}[t]{0.38\\textwidth}\\raggedleft ")
            .text(&labels.for_company)
            .markup(" \\textbf{")
            .text(&self.company.name)
            .markup("}\\par");
        match self
            .signature
            .as_ref()
            .and_then(|signature| signature.image)
        {
            Some("signature.jpg") => {
                doc.markup("\\vspace{4pt}\\includegraphics[height=14mm,width=\\linewidth,keepaspectratio]{signature.jpg}\\par");
            }
            Some(_) => {
                doc.markup("\\vspace{4pt}\\includegraphics[height=14mm,width=\\linewidth,keepaspectratio]{signature.png}\\par");
            }
            None => {
                doc.markup("\\vspace{28pt}");
            }
        }
        doc.markup("\\rule{0.8\\linewidth}{0.4pt}\\par ");
        if let Some(signature) = &self.signature {
            if !signature.name.is_empty() {
                doc.text(&signature.name).markup("\\par ");
            }
            if !signature.role.is_empty() {
                doc.text(&signature.role).markup("\\par ");
            }
        }
        doc.text(&labels.signatory).markup("\\end{minipage}\\par\n");
    }

    fn preview_page(&self, doc: &mut Document, language: Language) {
        let labels = language.labels();
        doc.markup("\\clearpage\n");
        if language.rtl() {
            doc.begin_rtl();
        }
        doc.markup("\\ArknoxHeading{")
            .text(&format!(
                "{}: {} {}",
                labels.language_preview,
                labels.quotation,
                self.number.as_deref().unwrap_or_default()
            ))
            .markup("}\\vspace{4pt}\n");
        doc.markup(
            "\\begin{tabular}{|L{0.45\\textwidth}|r|}\\hline\n\\rowcolor{ArknoxShade}\\textbf{",
        )
        .text(&labels.description)
        .markup("} & \\textbf{")
        .text(&labels.amount)
        .markup("}\\\\\\hline\n");
        for line in &self.lines {
            doc.text(&line.name)
                .markup(" & ")
                .text(&self.money(line.amount))
                .markup("\\\\\\hline\n");
        }
        doc.markup("\\end{tabular}\\par\\vspace{8pt}\n");
        self.totals_table(doc, labels);
        doc.markup("\\par\\vspace{6pt}");
        if self.sample_tax {
            doc.markup("{\\small\\color{ArknoxMuted}")
                .text(&labels.sample_tax_note)
                .markup("}\\par\n");
        }
        if language.rtl() {
            doc.end_rtl();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quantities_and_rates_read_naturally() {
        assert_eq!(quantity(100), "1");
        assert_eq!(quantity(150), "1.5");
        assert_eq!(quantity(125), "1.25");
        assert_eq!(quantity(-50), "-0.5");
        assert_eq!(rate(900), "9%");
        assert_eq!(rate(1850), "18.5%");
        assert_eq!(rate(1825), "18.25%");
        assert_eq!(rate(-150), "-1.5%");
        assert_eq!(rate(5), "0.05%");
    }

    #[test]
    fn the_sac_follows_its_label_in_right_to_left_text() {
        let party = || Party {
            name: "Arknox".to_owned(),
            lines: Vec::new(),
            tax_id: None,
        };
        let quotation = Quotation {
            language: Language::Ar,
            number: None,
            draft: true,
            date: NaiveDate::default(),
            valid_until: NaiveDate::default(),
            subject: String::new(),
            currency: "INR".to_owned(),
            logo: None,
            company: party(),
            client: party(),
            lines: vec![Line {
                name: "Website".to_owned(),
                details: String::new(),
                sac: "998314".to_owned(),
                quantity: 100,
                unit: Unit::Fixed,
                unit_price: 100,
                amount: 100,
            }],
            subtotal: 100,
            discount: 0,
            taxes: Vec::new(),
            sample_tax: false,
            total: 100,
            stages: Vec::new(),
            sections: Vec::new(),
            terms: String::new(),
            bank: Vec::new(),
            registrations: Vec::new(),
            signature: None,
            preview: Vec::new(),
        };
        let source = quotation.document().finish().unwrap();
        assert!(source.contains("\\ArknoxLR{SAC 998314}"), "{source}");
    }
}
