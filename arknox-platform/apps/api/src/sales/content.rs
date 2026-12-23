//! What a quotation says, checked, and its totals. Pure: no database.
//!
//! All money is integer minor units (`money.rs`). Quantities are stored in hundredths and
//! percentages in hundredths of a percent, so 1.5 hours is 150 and 33.33% is 3333.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::{
    billing::{conflict, invalid},
    clients::text,
    dtos::sales::{QuoteDocument, QuoteLine, QuoteSection, QuoteShow, QuoteStage},
    money::{self, MAX_OPERATION},
    rich_text,
};

pub const UNITS: [&str; 4] = ["fixed", "hour", "day", "month"];
pub const LANGUAGES: [&str; 3] = ["en", "hi", "ar"];
/// The longest stage title: billing's limit for an instalment title.
pub const STAGE_TITLE_LIMIT: usize = 120;
const MAX_LINES: usize = 100;
const MAX_STAGES: usize = 20;
const MAX_SECTIONS: usize = 20;
/// The largest quantity, in hundredths.
const MAX_QUANTITY: i64 = 100_000_000;
const WHOLE: i64 = 10_000;
/// The longest details of a line: characters of text, lines, and characters with the markup.
/// A table row cannot break across pages, so all of it has to fit on one.
const DETAILS_LIMIT: usize = 2_000;
const DETAILS_LINES: usize = 40;
const DETAILS_MARKUP_LIMIT: usize = 8_000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Line {
    pub pid: String,
    pub name: String,
    pub sac: String,
    /// Hundredths.
    pub quantity: i64,
    pub unit: String,
    pub rate: i64,
    /// Cleaned rich text; plain text in rows saved before 23 Dec 2026.
    pub details: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stage {
    pub pid: String,
    pub title: String,
    pub basis: String,
    /// Hundredths of a percent.
    pub percent: i64,
    pub amount: i64,
    pub due: String,
    pub date: Option<NaiveDate>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Section {
    pub pid: String,
    pub heading: String,
    pub body: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[allow(clippy::struct_excessive_bools)]
pub struct Show {
    pub company: bool,
    pub certificates: bool,
    pub bank: bool,
    pub signature: bool,
}

/// The `content` column of a version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Content {
    pub lines: Vec<Line>,
    pub discount: i64,
    pub tax: String,
    pub stages: Vec<Stage>,
    pub sections: Vec<Section>,
    pub terms: String,
    pub show: Show,
}

/// A whole document, checked.
#[derive(Debug, Clone)]
pub struct Checked {
    pub client_pid: uuid::Uuid,
    pub title: String,
    pub currency: String,
    pub valid_until: NaiveDate,
    pub language: String,
    pub content: Content,
}

const fn half_up(numerator: i128, denominator: i128) -> i128 {
    (numerator + denominator / 2) / denominator
}

/// A number with at most two decimals, in hundredths.
fn hundredths(value: f64) -> Option<i64> {
    if !value.is_finite() || value.abs() > 1e12 {
        return None;
    }
    let scaled = (value * 100.0).round();
    if value.mul_add(100.0, -scaled).abs() > 1e-6 {
        return None;
    }
    #[allow(clippy::cast_possible_truncation)]
    Some(scaled as i64)
}

#[allow(clippy::cast_precision_loss)]
pub(crate) fn decimal(hundredths: i64) -> f64 {
    hundredths as f64 / 100.0
}

fn pid(value: &str) -> loco_rs::Result<String> {
    let value = value.trim();
    if value.is_empty() || value.len() > 64 || value.chars().any(char::is_control) {
        Err(invalid("invalid_request"))
    } else {
        Ok(value.to_owned())
    }
}

/// A title: up to 150 characters, no `<` or `>`; empty is allowed in a draft.
fn title(value: &str) -> loco_rs::Result<String> {
    let value = text(value, 150, false)?;
    if value.contains(['<', '>']) {
        Err(invalid("invalid_name"))
    } else {
        Ok(value)
    }
}

fn day(value: &str) -> loco_rs::Result<NaiveDate> {
    NaiveDate::parse_from_str(value.trim(), "%Y-%m-%d").map_err(|_| invalid("invalid_request"))
}

fn line(input: &QuoteLine) -> loco_rs::Result<Line> {
    let quantity = hundredths(input.quantity)
        .filter(|quantity| (1..=MAX_QUANTITY).contains(quantity))
        .ok_or_else(|| invalid("invalid_amount"))?;
    if !(0..=MAX_OPERATION).contains(&input.rate) {
        return Err(invalid("invalid_amount"));
    }
    let unit = UNITS
        .iter()
        .find(|unit| **unit == input.unit)
        .ok_or_else(|| invalid("invalid_request"))?;
    let sac = text(&input.sac, 12, false)?;
    if !sac.bytes().all(|byte| byte.is_ascii_alphanumeric()) {
        return Err(invalid("invalid_request"));
    }
    let details = rich_text::clean_or_wrap(&input.details);
    if rich_text::text_length(&details) > DETAILS_LIMIT
        || rich_text::line_count(&details) > DETAILS_LINES
        || details.chars().count() > DETAILS_MARKUP_LIMIT
    {
        return Err(invalid("invalid_description"));
    }
    Ok(Line {
        pid: pid(&input.pid)?,
        name: title(&input.name)?,
        sac,
        quantity,
        unit: (*unit).to_owned(),
        rate: input.rate,
        details,
    })
}

fn stage(input: &QuoteStage) -> loco_rs::Result<Stage> {
    let (percent, amount) = match input.basis.as_str() {
        "percent" => (
            hundredths(input.percent)
                .filter(|percent| (1..=WHOLE).contains(percent))
                .ok_or_else(|| invalid("invalid_amount"))?,
            0,
        ),
        "amount" if money::is_amount(input.amount) => (0, input.amount),
        "amount" => return Err(invalid("invalid_amount")),
        _ => return Err(invalid("invalid_request")),
    };
    let date = match input.due.as_str() {
        "acceptance" | "milestone" => None,
        "date" => Some(day(input.date.as_deref().unwrap_or_default())?),
        _ => return Err(invalid("invalid_request")),
    };
    Ok(Stage {
        pid: pid(&input.pid)?,
        title: stage_title(&input.title)?,
        basis: input.basis.clone(),
        percent,
        amount,
        due: input.due.clone(),
        date,
    })
}

/// A stage becomes a billing instalment on acceptance, whose title holds 120 characters.
fn stage_title(value: &str) -> loco_rs::Result<String> {
    let value = title(value)?;
    if value.chars().count() > STAGE_TITLE_LIMIT {
        Err(invalid("invalid_name"))
    } else {
        Ok(value)
    }
}

fn section(input: &QuoteSection) -> loco_rs::Result<Section> {
    let body = rich_text::clean(&input.body);
    if body.chars().count() > rich_text::MAX_LENGTH {
        return Err(invalid("invalid_request"));
    }
    Ok(Section {
        pid: pid(&input.pid)?,
        heading: title(&input.heading)?,
        body,
    })
}

/// Checks a document from the builder.
///
/// Totals are checked too, so a saved draft always adds up: `invalid_amount` for an amount
/// out of range or a discount that leaves nothing, `over_total` when the schedule asks for
/// more than the amount before tax.
///
/// # Errors
///
/// `invalid_request`, `invalid_name`, `invalid_description` (the details of a line are too
/// long), `invalid_currency`, `invalid_amount`, `over_total`.
pub fn check(input: &QuoteDocument) -> loco_rs::Result<Checked> {
    let client_pid =
        uuid::Uuid::parse_str(input.client_pid.trim()).map_err(|_| invalid("invalid_request"))?;
    if money::minor_digits(&input.currency).is_none() {
        return Err(invalid("invalid_currency"));
    }
    if !LANGUAGES.contains(&input.language.as_str()) {
        return Err(invalid("invalid_request"));
    }
    // Staff cannot choose the tax until the CA has answered (sales-backend.md, Decisions).
    if input.tax != "auto" {
        return Err(invalid("invalid_request"));
    }
    if input.lines.len() > MAX_LINES
        || input.stages.len() > MAX_STAGES
        || input.sections.len() > MAX_SECTIONS
    {
        return Err(invalid("invalid_request"));
    }
    if input.discount < 0 {
        return Err(invalid("invalid_amount"));
    }
    let terms = rich_text::clean(&input.terms);
    if terms.chars().count() > rich_text::MAX_LENGTH {
        return Err(invalid("invalid_request"));
    }
    let content = Content {
        lines: input
            .lines
            .iter()
            .map(line)
            .collect::<loco_rs::Result<_>>()?,
        discount: input.discount,
        tax: "auto".to_owned(),
        stages: input
            .stages
            .iter()
            .map(stage)
            .collect::<loco_rs::Result<_>>()?,
        sections: input
            .sections
            .iter()
            .map(section)
            .collect::<loco_rs::Result<_>>()?,
        terms,
        show: Show {
            company: input.show.company,
            certificates: input.show.certificates,
            bank: input.show.bank,
            signature: input.show.signature,
        },
    };
    let checked = Checked {
        client_pid,
        title: title(&input.title)?,
        currency: input.currency.clone(),
        valid_until: day(&input.valid_until)?,
        language: input.language.clone(),
        content,
    };
    totals(&checked.content, 0, TaxKind::Igst)?;
    Ok(checked)
}

/// The document as the builder reads it.
#[must_use]
pub fn document(
    client_pid: uuid::Uuid,
    title: &str,
    currency: &str,
    valid_until: NaiveDate,
    language: &str,
    content: &Content,
) -> QuoteDocument {
    QuoteDocument {
        client_pid: client_pid.to_string(),
        title: title.to_owned(),
        currency: currency.to_owned(),
        valid_until: valid_until.format("%Y-%m-%d").to_string(),
        language: language.to_owned(),
        lines: content
            .lines
            .iter()
            .map(|line| QuoteLine {
                pid: line.pid.clone(),
                name: line.name.clone(),
                sac: line.sac.clone(),
                quantity: decimal(line.quantity),
                unit: line.unit.clone(),
                rate: line.rate,
                details: line.details.clone(),
            })
            .collect(),
        discount: content.discount,
        tax: content.tax.clone(),
        stages: content
            .stages
            .iter()
            .map(|stage| QuoteStage {
                pid: stage.pid.clone(),
                title: stage.title.clone(),
                basis: stage.basis.clone(),
                percent: decimal(stage.percent),
                amount: stage.amount,
                due: stage.due.clone(),
                date: stage.date.map(|date| date.format("%Y-%m-%d").to_string()),
            })
            .collect(),
        sections: content
            .sections
            .iter()
            .map(|section| QuoteSection {
                pid: section.pid.clone(),
                heading: section.heading.clone(),
                body: section.body.clone(),
            })
            .collect(),
        terms: content.terms.clone(),
        show: QuoteShow {
            company: content.show.company,
            certificates: content.show.certificates,
            bank: content.show.bank,
            signature: content.show.signature,
        },
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaxKind {
    CgstSgst,
    Igst,
}

impl TaxKind {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::CgstSgst => "cgst_sgst",
            Self::Igst => "igst",
        }
    }

    #[must_use]
    pub fn parse(value: &str) -> Self {
        if value == "cgst_sgst" {
            Self::CgstSgst
        } else {
            Self::Igst
        }
    }

    /// A client in India with the company's state pays CGST and SGST; anything else IGST,
    /// abroad included (D4, until the CA answers).
    #[must_use]
    pub fn between(company: (&str, &str), client: (&str, &str)) -> Self {
        let (company_country, company_region) = company;
        let (client_country, client_region) = client;
        let same = company_country == "IN"
            && client_country == "IN"
            && !company_region.is_empty()
            && company_region.eq_ignore_ascii_case(client_region);
        if same {
            Self::CgstSgst
        } else {
            Self::Igst
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Totals {
    pub line_amounts: Vec<i64>,
    pub subtotal: i64,
    pub discount: i64,
    pub taxable: i64,
    pub kind: TaxKind,
    pub rate_bp: i32,
    pub tax: i64,
    /// CGST is half the tax rounded down; SGST is the rest.
    pub cgst: i64,
    pub sgst: i64,
    pub total: i64,
    /// Before tax, one per stage.
    pub stage_amounts: Vec<i64>,
}

fn bounded(value: i128) -> loco_rs::Result<i64> {
    i64::try_from(value)
        .ok()
        .filter(|value| (0..=MAX_OPERATION).contains(value))
        .ok_or_else(|| invalid("invalid_amount"))
}

/// The stages' amounts before tax. A percentage is of the amount before tax, rounded half
/// up; when every stage is a percentage and they make 100%, the last takes the rounding.
pub(crate) fn stage_amounts(stages: &[Stage], taxable: i64) -> Vec<i64> {
    let mut amounts: Vec<i64> = stages
        .iter()
        .map(|stage| {
            if stage.basis == "percent" {
                i64::try_from(half_up(
                    i128::from(taxable) * i128::from(stage.percent),
                    i128::from(WHOLE),
                ))
                .unwrap_or(i64::MAX)
            } else {
                stage.amount
            }
        })
        .collect();
    let all_percent = stages.iter().all(|stage| stage.basis == "percent");
    let whole = stages.iter().map(|stage| stage.percent).sum::<i64>() == WHOLE;
    if all_percent && whole && !amounts.is_empty() {
        let last = amounts.len() - 1;
        let others: i64 = amounts[..last].iter().sum();
        amounts[last] = taxable - others;
    }
    amounts
}

/// # Errors
///
/// `invalid_amount` for an overflow, a discount that leaves nothing, or a discount with no
/// lines; `over_total` when the stages ask for more than the amount before tax.
pub fn totals(content: &Content, rate_bp: i32, kind: TaxKind) -> loco_rs::Result<Totals> {
    let line_amounts = content
        .lines
        .iter()
        .map(|line| {
            bounded(half_up(
                i128::from(line.quantity) * i128::from(line.rate),
                100,
            ))
        })
        .collect::<loco_rs::Result<Vec<_>>>()?;
    let subtotal = bounded(line_amounts.iter().map(|amount| i128::from(*amount)).sum())?;
    let discount = content.discount;
    if discount > 0 && discount >= subtotal {
        return Err(invalid("invalid_amount"));
    }
    let taxable = subtotal - discount;
    let tax = money::tax(taxable, rate_bp);
    let total = bounded(i128::from(taxable) + i128::from(tax))?;
    let (cgst, sgst) = match kind {
        TaxKind::CgstSgst => (tax / 2, tax - tax / 2),
        TaxKind::Igst => (0, 0),
    };
    let stage_amounts = stage_amounts(&content.stages, taxable);
    let scheduled: i128 = stage_amounts.iter().map(|amount| i128::from(*amount)).sum();
    // Rounded percentages of a tiny amount can leave less than nothing for the last stage.
    if scheduled > i128::from(taxable) || stage_amounts.iter().any(|amount| *amount < 0) {
        return Err(conflict("over_total"));
    }
    Ok(Totals {
        line_amounts,
        subtotal,
        discount,
        taxable,
        kind,
        rate_bp,
        tax,
        cgst,
        sgst,
        total,
        stage_amounts,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn content(lines: &[(i64, i64)], discount: i64, stages: Vec<Stage>) -> Content {
        Content {
            lines: lines
                .iter()
                .map(|(quantity, rate)| Line {
                    pid: "l".to_owned(),
                    name: "Work".to_owned(),
                    sac: String::new(),
                    quantity: *quantity,
                    unit: "hour".to_owned(),
                    rate: *rate,
                    details: String::new(),
                })
                .collect(),
            discount,
            tax: "auto".to_owned(),
            stages,
            sections: Vec::new(),
            terms: String::new(),
            show: Show {
                company: true,
                certificates: true,
                bank: true,
                signature: true,
            },
        }
    }

    fn percent(value: i64) -> Stage {
        Stage {
            pid: "s".to_owned(),
            title: "Stage".to_owned(),
            basis: "percent".to_owned(),
            percent: value,
            amount: 0,
            due: "acceptance".to_owned(),
            date: None,
        }
    }

    /// Test 1: line and total rounding, 1.5 hours, discounts, overflow.
    #[test]
    fn lines_and_totals_round_half_up() {
        // 1.5 x 333.33 = 499.995, rounded half up to 500.00.
        let totals = totals(&content(&[(150, 33_333)], 0, vec![]), 1800, TaxKind::Igst).unwrap();
        assert_eq!(totals.line_amounts, vec![50_000]);
        assert_eq!(totals.tax, 9_000);
        assert_eq!(totals.total, 59_000);
        assert!(super::totals(
            &content(&[(100, 1_000)], 1_000, vec![]),
            1800,
            TaxKind::Igst
        )
        .is_err());
        assert!(super::totals(
            &content(&[(100, 1_000)], 2_000, vec![]),
            1800,
            TaxKind::Igst
        )
        .is_err());
        assert!(super::totals(&content(&[], 1, vec![]), 1800, TaxKind::Igst).is_err());
        assert!(super::totals(
            &content(&[(MAX_QUANTITY, MAX_OPERATION)], 0, vec![]),
            1800,
            TaxKind::Igst
        )
        .is_err());
        assert_eq!(hundredths(1.5), Some(150));
        assert_eq!(hundredths(0.1 + 0.2), Some(30));
        assert_eq!(hundredths(1.555), None);
        assert_eq!(hundredths(f64::NAN), None);
    }

    /// Test 2: tax split for the same state, another state and abroad.
    #[test]
    fn tax_splits_by_place() {
        assert_eq!(
            TaxKind::between(("IN", "TR"), ("IN", "tr")),
            TaxKind::CgstSgst
        );
        assert_eq!(TaxKind::between(("IN", "TR"), ("IN", "WB")), TaxKind::Igst);
        assert_eq!(TaxKind::between(("IN", "TR"), ("AE", "")), TaxKind::Igst);
        assert_eq!(TaxKind::between(("IN", ""), ("IN", "")), TaxKind::Igst);
        // An odd tax: CGST one less than SGST, together the tax.
        let totals = totals(
            &content(&[(100, 5_005)], 0, vec![]),
            1800,
            TaxKind::CgstSgst,
        )
        .unwrap();
        assert_eq!(totals.tax, 901);
        assert_eq!((totals.cgst, totals.sgst), (450, 451));
        assert_eq!(totals.cgst + totals.sgst, totals.tax);
    }

    /// Test 3: stages above the amount before tax are refused; percentages close exactly.
    #[test]
    fn stages_stay_within_the_amount() {
        let thirds = vec![percent(3_333), percent(3_333), percent(3_334)];
        let totals = totals(&content(&[(100, 100_001)], 0, thirds), 1800, TaxKind::Igst).unwrap();
        assert_eq!(totals.stage_amounts.iter().sum::<i64>(), 100_001);
        // Quarters of 2 units round up to 1 each, which would leave -1 for the last.
        let quarters = vec![percent(2_500); 4];
        assert!(super::totals(&content(&[(100, 2)], 0, quarters), 1800, TaxKind::Igst).is_err());
        let over = vec![percent(6_000), percent(5_000)];
        assert!(super::totals(&content(&[(100, 1_000)], 0, over), 1800, TaxKind::Igst).is_err());
        let mut fixed = percent(0);
        fixed.basis = "amount".to_owned();
        fixed.amount = 1_001;
        assert!(super::totals(
            &content(&[(100, 1_000)], 0, vec![fixed]),
            1800,
            TaxKind::Igst
        )
        .is_err());
    }

    #[test]
    fn zero_digit_currencies_add_up() {
        // JPY has no minor digits: 3 x 1,500 yen.
        let totals = totals(&content(&[(300, 1_500)], 0, vec![]), 1000, TaxKind::Igst).unwrap();
        assert_eq!(totals.subtotal, 4_500);
        assert_eq!(totals.total, 4_950);
    }
}
