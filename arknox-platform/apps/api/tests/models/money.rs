use arknox_api::money::{gross, is_amount, minor_digits, tax, Covered, Rate, MAX_OPERATION};
use rand::Rng;

const GST: i32 = 1800;

#[test]
fn tax_rounds_half_up() {
    assert_eq!(tax(2_000_000, GST), 360_000);
    assert_eq!(tax(25, GST), 5);
    assert_eq!(tax(2, GST), 0);
    assert_eq!(tax(3, GST), 1);
    assert_eq!(tax(2_000_000, 0), 0);
}

#[test]
fn a_short_amount_covers_what_it_can_and_the_rest_completes_the_tax() {
    let none = Covered::default();
    let first = none.affordable(2_000_000, 1_000_000, GST);
    assert_eq!((first.amount, first.tax), (847_458, 152_542));
    assert_eq!(first.cost(), 1_000_000);

    let rest = first.next(2_000_000 - first.amount, GST);
    assert_eq!((rest.amount, rest.tax), (1_152_542, 207_458));
    assert_eq!(first.and(rest).amount, 2_000_000);
    assert_eq!(first.and(rest).tax, 360_000);
}

#[test]
fn an_unreachable_amount_leaves_one_minor_unit() {
    let part = Covered::default().affordable(100, 3, GST);
    assert_eq!((part.amount, part.cost()), (2, 2));
    assert_eq!(Covered::default().affordable(100, 0, GST).amount, 0);
    assert_eq!(Covered::default().affordable(100, 1_000, GST).amount, 100);
}

#[test]
fn any_split_has_tax_adding_up_to_the_whole() {
    let mut random = rand::rng();
    for _ in 0..2_000 {
        let amount = random.random_range(1..=5_000_000_i64);
        let rate = random.random_range(0..=10_000);
        let mut covered = Covered::default();
        while covered.amount < amount {
            let part = covered.next(random.random_range(1..=amount - covered.amount), rate);
            assert!(part.tax >= 0);
            covered = covered.and(part);
        }
        assert_eq!(covered.tax, tax(amount, rate), "{amount} at {rate}");
    }
}

#[test]
fn tax_drift_left_by_a_reversal_is_absorbed_by_the_next_part() {
    let short = Covered { amount: 3, tax: 0 };
    let rest = short.next(7, GST);
    assert_eq!(short.and(rest).tax, tax(10, GST));

    let over = Covered { amount: 1, tax: 1 };
    let next = over.next(1, GST);
    assert_eq!((next.amount, next.tax), (1, 0));
    let last = over.and(next).next(8, GST);
    assert_eq!(over.and(next).and(last).tax, tax(10, GST));
}

#[test]
fn a_us_dollar_bill_converts_and_credits_round_down() {
    let rate = Rate::from_micros(95_000_000).unwrap();
    let inr = minor_digits("INR").unwrap();
    assert_eq!(rate.to_local(gross(10_000, GST), inr), 1_121_000);

    let credit = rate.to_usd(500_000, inr);
    let part = Covered::default().affordable(10_000, credit, GST);
    assert_eq!((credit, part.amount, part.tax), (5_263, 4_460, 803));
}

#[test]
fn currencies_come_from_the_allow_list_with_their_minor_digits() {
    assert_eq!(minor_digits("JPY"), Some(0));
    assert_eq!(minor_digits("USD"), Some(2));
    assert_eq!(minor_digits("usd"), None);
    assert_eq!(minor_digits("BTC"), None);
    assert_eq!(minor_digits(""), None);
    let yen = Rate::from_micros(150_000_000).unwrap();
    assert!(Rate::from_micros(0).is_none());
    assert_eq!(yen.to_local(100, 0), 150);
    assert_eq!(yen.to_usd(150, 0), 100);
}

#[test]
fn only_positive_amounts_within_the_cap_are_accepted() {
    for bad in [0, -1, i64::MIN, MAX_OPERATION + 1, i64::MAX] {
        assert!(!is_amount(bad), "{bad}");
    }
    assert!(is_amount(1) && is_amount(MAX_OPERATION));
    assert_eq!(gross(i64::MAX, 10_000), i64::MAX);
}
