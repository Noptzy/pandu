use chrono::NaiveDate;
use pandu_domain::sales::SaleFieldError;
use pandu_domain::sales::sale::{check_date, check_quantity, check_revenue};

fn day(text: &str) -> NaiveDate {
    text.parse().expect("a date")
}

#[test]
fn today_is_allowed_but_tomorrow_and_last_century_are_not() {
    let today = day("2026-12-18");

    assert_eq!(check_date(today, today), Ok(today));
    assert_eq!(
        check_date(day("2026-12-19"), today),
        Err(SaleFieldError::DateInFuture)
    );
    assert!(check_date(day("2000-01-01"), today).is_ok());
    assert_eq!(
        check_date(day("1999-12-31"), today),
        Err(SaleFieldError::DateTooOld)
    );
}

#[test]
fn a_quantity_is_at_least_one_and_at_most_a_million() {
    assert_eq!(check_quantity(1), Ok(1));
    assert_eq!(check_quantity(1_000_000), Ok(1_000_000));
    for wrong in [0, -1, 1_000_001, i64::MIN, i64::MAX] {
        assert_eq!(
            check_quantity(wrong),
            Err(SaleFieldError::QuantityInvalid),
            "{wrong}"
        );
    }
}

#[test]
fn revenue_may_be_zero_but_never_negative() {
    assert_eq!(check_revenue(0), Ok(0));
    assert_eq!(check_revenue(1_000_000_000_000), Ok(1_000_000_000_000));
    for wrong in [-1, 1_000_000_000_001, i64::MAX] {
        assert_eq!(
            check_revenue(wrong),
            Err(SaleFieldError::RevenueInvalid),
            "{wrong}"
        );
    }
}
