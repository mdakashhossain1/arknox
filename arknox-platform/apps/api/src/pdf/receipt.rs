//! The payment receipt in the house style of the quotation: logo and title box, the two
//! parties, what the money paid, the totals and a note that it is not a tax invoice.
//!
//! Tax lines are printed as a sample until the tax rules are settled (`projects-billing.md`).

use chrono::NaiveDate;

use super::{
    labels::{Labels, Language},
    latex::Document,
    quotation::Party,
    PREAMBLE,
};
use crate::money;

/// One bill the payment covered: before tax, and its tax.
#[derive(Debug, Clone)]
pub struct Line {
    pub title: String,
    pub amount: i64,
    pub tax: i64,
}

#[derive(Debug, Clone)]
pub struct Receipt {
    pub language: Language,
    pub number: String,
    pub date: NaiveDate,
    pub currency: String,
    /// The logo's name in the compile folder.
    pub logo: Option<&'static str>,
    pub company: Party,
    pub client: Party,
    pub project: String,
    pub lines: Vec<Line>,
    pub tax_rate_bp: i32,
    /// How it was paid, in the document's language.
    pub method: String,
    pub reference: Option<String>,
    /// Money the payment brought beyond its bills, kept in the balance.
    pub extra: Option<(String, i64)>,
    /// What the gateway or bank charged, when not in the project's currency.
    pub charged: Option<(String, i64)>,
    pub reversed_on: Option<NaiveDate>,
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

impl Receipt {
    fn money(&self, amount: i64) -> String {
        format!(
            "{} {}",
            self.currency,
            money::grouped(amount, &self.currency)
        )
    }

    fn total(&self) -> i64 {
        self.lines
            .iter()
            .map(|line| line.amount.saturating_add(line.tax))
            .sum()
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
        }
        self.header(&mut doc, labels);
        self.parties(&mut doc, labels);
        self.lines(&mut doc, labels);
        self.totals(&mut doc, labels);
        self.notes(&mut doc, labels);
        if self.language.rtl() {
            doc.end_rtl();
        }
        doc.markup("\\end{document}\n");
        doc
    }

    fn header(&self, doc: &mut Document, labels: &Labels) {
        doc.markup("\\begin{minipage}[t]{0.56\\textwidth}\\vspace{0pt}");
        match self.logo {
            Some("logo.jpg") => {
                doc.markup("\\includegraphics[height=20mm,width=\\linewidth,keepaspectratio]{logo.jpg}\\par");
            }
            Some(_) => {
                doc.markup("\\includegraphics[height=20mm,width=\\linewidth,keepaspectratio]{logo.png}\\par");
            }
            None => {
                doc.markup("{\\LARGE\\bfseries\\color{ArknoxBrand}")
                    .text(&self.company.name)
                    .markup("}\\par");
            }
        }
        doc.markup("\\end{minipage}\\hfill\\begin{minipage}[t]{0.40\\textwidth}\\vspace{0pt}")
            .markup("\\setlength{\\fboxsep}{0pt}\\fcolorbox{ArknoxBrand}{ArknoxShade}{\\begin{tabular}{@{\\hspace{8pt}}L{\\dimexpr\\linewidth-18pt\\relax}@{\\hspace{8pt}}}")
            .markup("{\\Large\\bfseries\\color{ArknoxBrand}")
            .text(&labels.receipt.to_uppercase())
            .markup("}\\\\\n")
            .text(&labels.number)
            .markup(" \\textbf{")
            .text(&self.number)
            .markup("}\\\\\n")
            .text(&labels.paid_on)
            .markup(": ")
            .text(&self.date.format("%Y-%m-%d").to_string())
            .markup("\\\\\n{\\large\\bfseries ")
            .text(&labels.received)
            .markup(" ")
            .text(&money::shown(self.total(), &self.currency))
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
            .text(&labels.received_from)
            .markup("}\\\\\\hline\n");
        Self::party(doc, labels, &self.company);
        doc.markup(" & ");
        Self::party(doc, labels, &self.client);
        doc.markup("\\\\\\hline\n\\end{longtable}\\vspace{-6pt}\n\\textbf{")
            .text(&labels.project)
            .markup(":} ")
            .text(&self.project)
            .markup("\\par\n\\textbf{")
            .text(&labels.method)
            .markup(":} ")
            .text(&self.method);
        if let Some(reference) = self.reference.as_ref().filter(|text| !text.is_empty()) {
            doc.markup(" \\quad \\textbf{")
                .text(&labels.reference)
                .markup(":} ")
                .text(reference);
        }
        doc.markup("\\par\\vspace{6pt}\n");
    }

    fn lines(&self, doc: &mut Document, labels: &Labels) {
        doc.markup("\\begin{longtable}{|r|L{0.52\\textwidth}|r|r|}\\hline\n\\rowcolor{ArknoxShade}\\textbf{")
            .text(&labels.item)
            .markup("} & \\textbf{")
            .text(&labels.description)
            .markup("} & \\textbf{")
            .text(&labels.amount)
            .markup("} & \\textbf{")
            .text(&format!(
                "{} {} ({})",
                labels.tax,
                rate(self.tax_rate_bp),
                labels.sample
            ))
            .markup("}\\\\\\hline\n");
        for (index, line) in self.lines.iter().enumerate() {
            doc.text(&(index + 1).to_string())
                .markup(" & ")
                .text(&line.title)
                .markup(" & ")
                .text(&self.money(line.amount))
                .markup(" & ")
                .text(&self.money(line.tax))
                .markup("\\\\\\hline\n");
        }
        doc.markup("\\end{longtable}\n");
    }

    fn totals(&self, doc: &mut Document, labels: &Labels) {
        let before: i64 = self.lines.iter().map(|line| line.amount).sum();
        let tax: i64 = self.lines.iter().map(|line| line.tax).sum();
        doc.markup("\\hfill\\begin{tabular}{|l|r|}\\hline\n")
            .text(&labels.amount_before_tax)
            .markup(" & ")
            .text(&self.money(before))
            .markup("\\\\\\hline\n")
            .text(&format!(
                "{} {} ({})",
                labels.tax,
                rate(self.tax_rate_bp),
                labels.sample
            ))
            .markup(" & ")
            .text(&self.money(tax))
            .markup("\\\\\\hline\n\\rowcolor{ArknoxShade}\\textbf{")
            .text(&labels.received)
            .markup("} & \\textbf{")
            .text(&self.money(before.saturating_add(tax)))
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
        doc.markup("\\end{tabular}\\par\\vspace{10pt}\n");
    }

    fn notes(&self, doc: &mut Document, labels: &Labels) {
        if let Some(day) = self.reversed_on {
            doc.markup("{\\bfseries\\color{ArknoxBrand}")
                .text(
                    &labels
                        .reversed_on
                        .replace("{date}", &day.format("%Y-%m-%d").to_string()),
                )
                .markup("}\\par\\vspace{4pt}\n");
        }
        doc.markup("{\\small\\color{ArknoxMuted}")
            .text(&labels.receipt_note)
            .markup(" ")
            .text(&labels.sample_tax_note)
            .markup("}\\par\n");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rates_read_as_people_write_them() {
        assert_eq!(rate(1800), "18%");
        assert_eq!(rate(750), "7.5%");
    }
}
