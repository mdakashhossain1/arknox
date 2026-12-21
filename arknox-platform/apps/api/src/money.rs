//! Integer arithmetic on minor units. Rates of tax are basis points.

use std::fmt::Write;

use sea_orm::prelude::Decimal;

pub const MAX_OPERATION: i64 = 10_000_000_000_000;
/// Keeps every balance exact in JavaScript.
pub const MAX_BALANCE: i64 = 9_000_000_000_000_000;

const CURRENCIES: [(&str, u32); 10] = [
    ("INR", 2),
    ("USD", 2),
    ("EUR", 2),
    ("GBP", 2),
    ("AED", 2),
    ("SAR", 2),
    ("JPY", 0),
    ("CAD", 2),
    ("AUD", 2),
    ("SGD", 2),
];
const BASIS: i128 = 10_000;
const MICROS: i128 = 1_000_000;
const USD_UNIT: i128 = 100;

/// The allow-list, in the order auto-pay uses other balances.
pub fn currencies() -> impl Iterator<Item = &'static str> {
    CURRENCIES.iter().map(|(code, _)| *code)
}

#[must_use]
pub fn minor_digits(currency: &str) -> Option<u32> {
    CURRENCIES
        .iter()
        .find(|(code, _)| *code == currency)
        .map(|(_, digits)| *digits)
}

#[must_use]
pub const fn is_amount(value: i64) -> bool {
    value > 0 && value <= MAX_OPERATION
}

fn saturated(value: i128) -> i64 {
    i64::try_from(value).unwrap_or(if value < 0 { i64::MIN } else { i64::MAX })
}

#[must_use]
pub fn major(amount: i64, currency: &str) -> String {
    let digits = minor_digits(currency).unwrap_or(2);
    Decimal::new(amount, digits).to_string()
}

/// The amount with its digit groups, as printed on documents: Indian grouping for INR
/// (`2,40,000.00`), thousands otherwise (`240,000.00`). Western digits in every language.
#[must_use]
pub fn grouped(amount: i64, currency: &str) -> String {
    let digits = minor_digits(currency).unwrap_or(2);
    let unit = 10_u64.pow(digits);
    let absolute = amount.unsigned_abs();
    let whole = (absolute / unit).to_string();
    let mut groups: Vec<&str> = Vec::new();
    let mut rest = whole.as_str();
    let first = if rest.len() > 3 { rest.len() - 3 } else { 0 };
    groups.push(&rest[first..]);
    rest = &rest[..first];
    let size = if currency == "INR" { 2 } else { 3 };
    while !rest.is_empty() {
        let at = rest.len().saturating_sub(size);
        groups.push(&rest[at..]);
        rest = &rest[..at];
    }
    groups.reverse();
    let sign = if amount < 0 { "-" } else { "" };
    let mut out = format!("{sign}{}", groups.join(","));
    if digits > 0 {
        let fraction = absolute % unit;
        let width = usize::try_from(digits).unwrap_or(2);
        let _ = write!(out, ".{fraction:0width$}");
    }
    out
}

/// The sign printed next to a total, where the currency has a common one.
#[must_use]
pub fn symbol(currency: &str) -> Option<&'static str> {
    match currency {
        "INR" => Some("₹"),
        "USD" => Some("$"),
        "EUR" => Some("€"),
        "GBP" => Some("£"),
        "JPY" => Some("¥"),
        _ => None,
    }
}

/// An amount as mail and headlines show it.
///
/// [`grouped`] for the currency (Indian groups only for INR, the currency's own minor digits) with its [`symbol`] where it has a common
/// one, else its code (`₹1,20,000.00`, `$1,250.00`, `¥1,500`, `AED 1,250.00`). A minus
/// comes before the sign. Western digits in every language.
#[must_use]
pub fn shown(amount: i64, currency: &str) -> String {
    let grouped = grouped(amount, currency);
    let (minus, digits) = grouped
        .strip_prefix('-')
        .map_or(("", grouped.as_str()), |rest| ("-", rest));
    symbol(currency).map_or_else(
        || format!("{minus}{currency} {digits}"),
        |symbol| format!("{minus}{symbol}{digits}"),
    )
}

const fn half_up(numerator: i128, denominator: i128) -> i128 {
    (numerator + denominator / 2) / denominator
}

#[must_use]
pub fn tax(amount: i64, rate_bp: i32) -> i64 {
    saturated(half_up(i128::from(amount) * i128::from(rate_bp), BASIS))
}

#[must_use]
pub fn gross(amount: i64, rate_bp: i32) -> i64 {
    amount.saturating_add(tax(amount, rate_bp))
}

/// A pre-tax amount of one instalment with the tax recorded on it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Covered {
    pub amount: i64,
    pub tax: i64,
}

impl Covered {
    #[must_use]
    pub const fn cost(self) -> i64 {
        self.amount.saturating_add(self.tax)
    }

    #[must_use]
    pub const fn and(self, part: Self) -> Self {
        Self {
            amount: self.amount.saturating_add(part.amount),
            tax: self.tax.saturating_add(part.tax),
        }
    }

    /// The part that covers `more` on top of this. Its tax brings the total recorded
    /// up to the tax of the whole, so parts add up even after one of them was reversed.
    #[must_use]
    pub fn next(self, more: i64, rate_bp: i32) -> Self {
        let due = tax(self.amount.saturating_add(more), rate_bp);
        Self {
            amount: more,
            tax: due.saturating_sub(self.tax).max(0),
        }
    }

    /// The largest part of `open` whose cost is within `available`.
    #[must_use]
    pub fn affordable(self, open: i64, available: i64, rate_bp: i32) -> Self {
        let (mut low, mut high) = (0, open.max(0));
        while low < high {
            let middle = low + (high - low + 1) / 2;
            if self.next(middle, rate_bp).cost() <= available {
                low = middle;
            } else {
                high = middle - 1;
            }
        }
        if low == 0 {
            Self::default()
        } else {
            self.next(low, rate_bp)
        }
    }
}

/// Units of a local currency for one US dollar, in millionths.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rate(i64);

impl Rate {
    #[must_use]
    pub const fn micros(self) -> i64 {
        self.0
    }

    #[must_use]
    pub const fn from_micros(micros: i64) -> Option<Self> {
        if micros > 0 {
            Some(Self(micros))
        } else {
            None
        }
    }

    #[must_use]
    pub fn to_local(self, usd_minor: i64, local_digits: u32) -> i64 {
        saturated(half_up(
            i128::from(usd_minor) * i128::from(self.0) * 10_i128.pow(local_digits),
            MICROS * USD_UNIT,
        ))
    }

    /// Rounded down, so a credit is never more than the money.
    #[must_use]
    pub fn to_usd(self, local_minor: i64, local_digits: u32) -> i64 {
        saturated(
            i128::from(local_minor) * MICROS * USD_UNIT
                / (i128::from(self.0) * 10_i128.pow(local_digits)),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_digits_by_currency() {
        assert_eq!(grouped(24_000_000, "INR"), "2,40,000.00");
        assert_eq!(grouped(123_456_789_012, "INR"), "1,23,45,67,890.12");
        assert_eq!(grouped(24_000_000, "USD"), "240,000.00");
        assert_eq!(grouped(5, "INR"), "0.05");
        assert_eq!(grouped(-123_456, "EUR"), "-1,234.56");
        assert_eq!(grouped(1_500_000, "JPY"), "1,500,000");
        assert_eq!(grouped(99_900, "INR"), "999.00");
    }

    #[test]
    fn amounts_show_each_currency_its_own_way() {
        assert_eq!(shown(12_000_000, "INR"), "₹1,20,000.00");
        assert_eq!(shown(12_000_000, "USD"), "$120,000.00");
        assert_eq!(shown(12_000_000, "EUR"), "€120,000.00");
        assert_eq!(shown(12_000_000, "GBP"), "£120,000.00");
        assert_eq!(shown(1_500_000, "JPY"), "¥1,500,000");
        assert_eq!(shown(125_000, "AED"), "AED 1,250.00");
        assert_eq!(shown(12_000_000, "SAR"), "SAR 120,000.00");
        // Dollars other than the US dollar keep their code, so they are not mistaken for it.
        assert_eq!(shown(12_000_000, "CAD"), "CAD 120,000.00");
        assert_eq!(shown(-123_456, "EUR"), "-€1,234.56");
        assert_eq!(shown(-125_000, "AED"), "-AED 1,250.00");
    }
}
