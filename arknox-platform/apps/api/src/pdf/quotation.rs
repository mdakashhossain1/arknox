//! The quotation document in the house style of the packages file.
//!
//! Title box, ruled grid tables with a repeated header, a terms box and centred page
//! numbers. Totals are worked out by the caller; this only lays them out.

use chrono::NaiveDate;

use super::{
    labels::{Labels, Language},
    latex::Document,
    PREAMBLE,
};
use crate::money;

#[derive(Debug, Clone)]
pub struct Party {
    pub name: String,
    /// Address and contact lines, as entered.
    pub lines: Vec<String>,
    pub tax_id: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Line {
    pub description: String,
    /// Thousandths: 1500 is 1.5.
    pub quantity_milli: i64,
    pub unit_price: i64,
    pub amount: i64,
}

#[derive(Debug, Clone)]
pub struct Tax {
    /// As printed, for example `CGST`.
    pub name: String,
    pub rate_bp: i32,
    pub amount: i64,
}

#[derive(Debug, Clone)]
pub struct Stage {
    pub name: String,
    pub amount: i64,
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
    pub terms: Vec<String>,
    pub bank: Vec<String>,
    pub registrations: Vec<String>,
    /// Extra pages repeating the totals with these languages' labels.
    pub preview: Vec<Language>,
}

fn quantity(milli: i64) -> String {
    let sign = if milli < 0 { "-" } else { "" };
    let absolute = milli.unsigned_abs();
    let fraction = absolute % 1000;
    if fraction == 0 {
        format!("{sign}{}", absolute / 1000)
    } else {
        let fraction = format!("{fraction:03}");
        format!(
            "{sign}{}.{}",
            absolute / 1000,
            fraction.trim_end_matches('0')
        )
    }
}

fn rate(rate_bp: i32) -> String {
    let sign = if rate_bp < 0 { "-" } else { "" };
    let absolute = rate_bp.unsigned_abs();
    let fraction = absolute % 100;
    if fraction == 0 {
        format!("{sign}{}%", absolute / 100)
    } else {
        let fraction = format!("{fraction:02}");
        format!(
            "{sign}{}.{}%",
            absolute / 100,
            fraction.trim_end_matches('0')
        )
    }
}

fn date(value: NaiveDate) -> String {
    value.format("%Y-%m-%d").to_string()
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
        let grouped = money::grouped(self.total, &self.currency);
        money::symbol(&self.currency).map_or_else(
            || format!("{} {grouped}", self.currency),
            |symbol| format!("{symbol}{grouped}"),
        )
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
        doc.markup("\\begin{minipage}[t]{0.56\\textwidth}\\vspace{0pt}{\\LARGE\\bfseries\\color{ArknoxBrand}")
            .text(&self.company.name)
            .markup("}\\par\\vspace{2pt}{\\small\\color{ArknoxMuted}");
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
        for line in &party.lines {
            doc.markup("\\leavevmode\\newline{}").text(line);
        }
        if let Some(tax_id) = &party.tax_id {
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
        doc.markup("\\\\\\hline\n\\end{longtable}\\vspace{-6pt}\n\\textbf{")
            .text(&labels.subject)
            .markup(":} ")
            .text(&self.subject)
            .markup("\\par\n");
    }

    fn items(&self, doc: &mut Document, labels: &Labels) {
        doc.markup(
            "\\begin{longtable}{|r|L{0.46\\textwidth}|r|r|r|}\\hline\n\\rowcolor{ArknoxShade}",
        );
        Self::item_header(doc, labels);
        doc.markup("\\endfirsthead\n\\hline\\rowcolor{ArknoxShade}");
        Self::item_header(doc, labels);
        doc.markup("\\endhead\n");
        for (index, line) in self.lines.iter().enumerate() {
            doc.text(&(index + 1).to_string())
                .markup(" & ")
                .text(&line.description)
                .markup(" & ")
                .text(&quantity(line.quantity_milli))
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
            let mut name = format!("{} {}", tax.name, rate(tax.rate_bp));
            if self.sample_tax {
                name = format!("{name} ({})", labels.sample);
            }
            doc.text(&name)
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
        doc.markup("\\ArknoxHeading{")
            .text(&labels.payment_schedule)
            .markup("}\\begin{tabular}{|r|L{0.55\\textwidth}|r|}\\hline\n\\rowcolor{ArknoxShade}\\textbf{")
            .text(&labels.item)
            .markup("} & \\textbf{")
            .text(&labels.stage)
            .markup("} & \\textbf{")
            .text(&labels.amount)
            .markup("}\\\\\\hline\n");
        for (index, stage) in self.stages.iter().enumerate() {
            doc.text(&(index + 1).to_string())
                .markup(" & ")
                .text(&stage.name)
                .markup(" & ")
                .text(&self.money(stage.amount))
                .markup("\\\\\\hline\n");
        }
        doc.markup("\\end{tabular}\\par\n");
    }

    /// Not boxed: a box cannot break across pages, and long terms must not be cut off.
    fn terms(&self, doc: &mut Document, labels: &Labels) {
        if self.terms.is_empty() {
            return;
        }
        doc.markup(
            "\\vspace{6pt}{\\color{ArknoxRule}\\hrule}\\vspace{4pt}{\\bfseries\\color{ArknoxBrand}",
        )
        .text(&labels.terms)
        .markup("}\\begin{enumerate}[label=\\arabic*.,topsep=4pt,itemsep=2pt]\n");
        for term in &self.terms {
            doc.markup("\\item ").text(term).markup("\n");
        }
        doc.markup("\\end{enumerate}\\vspace{4pt}{\\color{ArknoxRule}\\hrule}\\par\n");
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
            .markup("}\\par\\vspace{28pt}\\rule{0.8\\linewidth}{0.4pt}\\par ")
            .text(&labels.signatory)
            .markup("\\end{minipage}\\par\n");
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
            doc.text(&line.description)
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
        assert_eq!(quantity(1000), "1");
        assert_eq!(quantity(1500), "1.5");
        assert_eq!(quantity(1250), "1.25");
        assert_eq!(rate(900), "9%");
        assert_eq!(rate(1850), "18.5%");
        assert_eq!(rate(1825), "18.25%");
        assert_eq!(quantity(-500), "-0.5");
        assert_eq!(rate(-150), "-1.5%");
        assert_eq!(rate(5), "0.05%");
    }
}
