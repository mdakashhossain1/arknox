//! Integer arithmetic on minor units. Rates of tax are basis points.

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
