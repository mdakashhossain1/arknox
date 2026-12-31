//! An amount in English words, as cheques and invoices write it: Indian groups (lakh, crore)
//! for INR, thousands, millions and billions for the rest.

use crate::money;

const ONES: [&str; 20] = [
    "Zero",
    "One",
    "Two",
    "Three",
    "Four",
    "Five",
    "Six",
    "Seven",
    "Eight",
    "Nine",
    "Ten",
    "Eleven",
    "Twelve",
    "Thirteen",
    "Fourteen",
    "Fifteen",
    "Sixteen",
    "Seventeen",
    "Eighteen",
    "Nineteen",
];
const TENS: [&str; 10] = [
    "", "", "Twenty", "Thirty", "Forty", "Fifty", "Sixty", "Seventy", "Eighty", "Ninety",
];
const INDIAN: [(&str, u64); 3] = [("Crore", 10_000_000), ("Lakh", 100_000), ("Thousand", 1000)];
const INTERNATIONAL: [(&str, u64); 4] = [
    ("Trillion", 1_000_000_000_000),
    ("Billion", 1_000_000_000),
    ("Million", 1_000_000),
    ("Thousand", 1000),
];

fn below_hundred(number: u64) -> String {
    let index = usize::try_from(number).unwrap_or(0);
    if index < 20 {
        ONES[index].to_owned()
    } else if index % 10 == 0 {
        TENS[index / 10].to_owned()
    } else {
        format!("{}-{}", TENS[index / 10], ONES[index % 10])
    }
}

fn below_thousand(number: u64) -> String {
    let rest = number % 100;
    match (number / 100, rest) {
        (0, _) => below_hundred(rest),
        (hundreds, 0) => format!("{} Hundred", ONES[usize::try_from(hundreds).unwrap_or(0)]),
        (hundreds, _) => format!(
            "{} Hundred {}",
            ONES[usize::try_from(hundreds).unwrap_or(0)],
            below_hundred(rest)
        ),
    }
}

fn grouped(number: u64, scales: &[(&str, u64)]) -> String {
    let mut parts = Vec::new();
    let mut rest = number;
    for (name, size) in scales {
        let count = rest / size;
        rest %= size;
        if count > 0 {
            let count = if count >= 1000 && *size > 1000 {
                grouped(count, scales)
            } else {
                below_thousand(count)
            };
            parts.push(format!("{count} {name}"));
        }
    }
    if rest > 0 || parts.is_empty() {
        parts.push(below_thousand(rest));
    }
    parts.join(" ")
}

/// The whole number in words, such as `Five Lakh Forty-Five Thousand`.
#[must_use]
pub fn number(value: u64, indian: bool) -> String {
    grouped(value, if indian { &INDIAN } else { &INTERNATIONAL })
}

/// (singular, plural) of the major unit, and of the minor unit where the currency has one.
fn names(currency: &str) -> ((&str, &str), Option<(&str, &str)>) {
    match currency {
        "INR" => (("Rupee", "Rupees"), Some(("Paisa", "Paise"))),
        "USD" => (("Dollar", "Dollars"), Some(("Cent", "Cents"))),
        "EUR" => (("Euro", "Euros"), Some(("Cent", "Cents"))),
        "GBP" => (("Pound", "Pounds"), Some(("Penny", "Pence"))),
        "AED" => (("Dirham", "Dirhams"), Some(("Fils", "Fils"))),
        "SAR" => (("Riyal", "Riyals"), Some(("Halala", "Halalas"))),
        "JPY" => (("Yen", "Yen"), None),
        "CAD" => (
            ("Canadian Dollar", "Canadian Dollars"),
            Some(("Cent", "Cents")),
        ),
        "AUD" => (
            ("Australian Dollar", "Australian Dollars"),
            Some(("Cent", "Cents")),
        ),
        "SGD" => (
            ("Singapore Dollar", "Singapore Dollars"),
            Some(("Cent", "Cents")),
        ),
        _ => (("", ""), None),
    }
}

/// An amount in minor units as words, such as `Five Hundred Forty-Nine Rupees and Fifty Paise
/// Only`. A negative amount starts with `Minus`.
#[must_use]
pub fn amount(minor: i64, currency: &str) -> String {
    let digits = money::minor_digits(currency).unwrap_or(2);
    let unit = 10_u64.pow(digits);
    let absolute = minor.unsigned_abs();
    let (whole, fraction) = (absolute / unit, absolute % unit);
    let ((one, many), subunit) = names(currency);
    let major = if one.is_empty() {
        currency
    } else if whole == 1 {
        one
    } else {
        many
    };
    let mut out = String::new();
    if minor < 0 {
        out.push_str("Minus ");
    }
    out.push_str(&number(whole, currency == "INR"));
    out.push(' ');
    out.push_str(major);
    if fraction > 0 {
        let (one, many) = subunit.unwrap_or(("hundredth", "hundredths"));
        out.push_str(" and ");
        out.push_str(&number(fraction, currency == "INR"));
        out.push(' ');
        out.push_str(if fraction == 1 { one } else { many });
    }
    out.push_str(" Only");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indian_groups_for_rupees() {
        assert_eq!(amount(54_900, "INR"), "Five Hundred Forty-Nine Rupees Only");
        assert_eq!(
            amount(1_180_000_000 + 50, "INR"),
            "One Crore Eighteen Lakh Rupees and Fifty Paise Only"
        );
        assert_eq!(amount(100, "INR"), "One Rupee Only");
        assert_eq!(amount(0, "INR"), "Zero Rupees Only");
        assert_eq!(number(245_000, true), "Two Lakh Forty-Five Thousand");
    }

    #[test]
    fn thousands_for_other_currencies() {
        assert_eq!(
            amount(24_500_005, "USD"),
            "Two Hundred Forty-Five Thousand Dollars and Five Cents Only"
        );
        assert_eq!(
            amount(1_234_567_800, "EUR"),
            "Twelve Million Three Hundred Forty-Five Thousand Six Hundred Seventy-Eight Euros Only"
        );
        assert_eq!(amount(1_500, "JPY"), "One Thousand Five Hundred Yen Only");
        assert_eq!(amount(-1_000, "GBP"), "Minus Ten Pounds Only");
    }

    #[test]
    fn large_numbers_group_again() {
        assert_eq!(number(100_000_000_000, false), "One Hundred Billion");
        assert_eq!(number(10_000_000_000, true), "One Thousand Crore");
    }
}
