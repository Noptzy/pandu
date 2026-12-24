use chrono::NaiveDate;
use pandu_domain::production::{DailyUnits, SalesWindow, per_day};
use uuid::Uuid;

fn day(text: &str) -> NaiveDate {
    text.parse().expect("a date")
}

fn sold(item: u128, date: &str, units: u64) -> DailyUnits {
    DailyUnits {
        menu_item_id: Uuid::from_u128(item),
        date: day(date),
        units,
        rows: 1,
    }
}

#[test]
fn the_window_holds_thirty_days_and_splits_them_in_half() {
    let window = SalesWindow::ending(day("2026-12-30"));

    assert_eq!(window.from, day("2026-12-01"));
    assert_eq!(window.recent_from, day("2026-12-16"));
    assert_eq!(window.to, day("2026-12-30"));
}

#[test]
fn days_outside_the_window_do_not_count() {
    let window = SalesWindow::ending(day("2026-12-30"));

    let summary = window.summarise(&[
        sold(1, "2026-11-30", 100),
        sold(1, "2026-12-31", 100),
        sold(1, "2026-12-01", 2),
        sold(1, "2026-12-30", 4),
    ]);

    assert_eq!(summary.rows, 2);
    assert_eq!(summary.sale_days, 2);
    assert_eq!(summary.item(Uuid::from_u128(1)).total, 6);
}

#[test]
fn a_day_with_two_menus_is_one_sale_day_and_halves_are_kept_apart() {
    let window = SalesWindow::ending(day("2026-12-30"));

    let summary = window.summarise(&[
        sold(1, "2026-12-15", 3),
        sold(1, "2026-12-16", 5),
        sold(2, "2026-12-16", 7),
    ]);

    assert_eq!((summary.recent_days, summary.earlier_days), (1, 1));
    assert_eq!(summary.sale_days, 2);
    let first = summary.item(Uuid::from_u128(1));
    assert_eq!((first.recent, first.earlier, first.total), (5, 3, 8));
    assert!((summary.daily_rate(Uuid::from_u128(2)) - 3.5).abs() < f64::EPSILON);
}

#[test]
fn no_sales_means_no_rate_instead_of_a_division_by_zero() {
    let summary = SalesWindow::ending(day("2026-12-30")).summarise(&[]);

    assert_eq!(summary.sale_days, 0);
    assert!(summary.daily_rate(Uuid::from_u128(1)).abs() < f64::EPSILON);
    assert!(per_day(10, 0).abs() < f64::EPSILON);
}
