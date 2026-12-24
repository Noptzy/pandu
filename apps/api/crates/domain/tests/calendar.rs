use chrono::{DateTime, NaiveDate, Utc};
use pandu_domain::calendar::{business_date, plan_date};

fn at(text: &str) -> DateTime<Utc> {
    text.parse().expect("an RFC 3339 time")
}

fn day(text: &str) -> NaiveDate {
    text.parse().expect("a date")
}

#[test]
fn the_business_day_turns_at_midnight_in_jakarta_not_in_utc() {
    assert_eq!(business_date(at("2026-12-16T16:59:59Z")), day("2026-12-16"));
    assert_eq!(business_date(at("2026-12-16T17:00:00Z")), day("2026-12-17"));
}

#[test]
fn the_plan_is_for_tomorrow_even_across_a_year_end() {
    assert_eq!(plan_date(at("2026-12-16T03:00:00Z")), day("2026-12-17"));
    assert_eq!(plan_date(at("2026-12-31T10:00:00Z")), day("2027-01-01"));
    assert_eq!(plan_date(at("2026-12-31T18:00:00Z")), day("2027-01-02"));
}
