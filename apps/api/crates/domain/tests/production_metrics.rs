mod kitchen_support;

use chrono::NaiveDate;
use kitchen_support::menu;
use pandu_domain::production::metrics::{GROWTH_CAP, raw_metrics};
use pandu_domain::production::{Criterion, DailyUnits, SalesSummary, SalesWindow};

fn summary(rows: &[(u128, u32, u64)]) -> SalesSummary {
    let today = NaiveDate::from_ymd_opt(2026, 12, 30).unwrap();
    let sales: Vec<DailyUnits> = rows
        .iter()
        .map(|(item, day, units)| DailyUnits {
            menu_item_id: uuid::Uuid::from_u128(*item),
            date: NaiveDate::from_ymd_opt(2026, 12, *day).unwrap(),
            units: *units,
            rows: 1,
        })
        .collect();
    SalesWindow::ending(today).summarise(&sales)
}

fn value(item: u128, summary: &SalesSummary, criterion: Criterion) -> f64 {
    let item = menu(item, "Kopi", 24_000, 8_000, 4, 2);
    raw_metrics(&item, summary).unwrap().get(criterion)
}

fn close(left: f64, right: f64) -> bool {
    (left - right).abs() < 1e-9
}

#[test]
fn the_six_values_come_from_the_menu_and_its_sales() {
    let sales = summary(&[(1, 10, 4), (1, 20, 8)]);

    assert!(close(value(1, &sales, Criterion::AverageSales), 6.0));
    assert!(close(value(1, &sales, Criterion::Margin), 16_000.0));
    assert!(close(value(1, &sales, Criterion::Growth), 2.0));
    assert!(close(value(1, &sales, Criterion::StockTurnover), 0.6));
    assert!(close(value(1, &sales, Criterion::ProductionCost), 8_000.0));
    assert!(close(
        value(1, &sales, Criterion::SpoilageRisk),
        10.0 / 12.0
    ));
}

#[test]
fn growth_is_neutral_while_the_business_has_no_earlier_half() {
    let sales = summary(&[(1, 20, 8)]);

    assert!(close(value(1, &sales, Criterion::Growth), 1.0));
}

#[test]
fn growth_is_capped_and_a_menu_that_stopped_selling_grows_by_nothing() {
    let jumped = summary(&[(1, 10, 1), (1, 20, 50), (2, 10, 9)]);

    assert!(close(value(1, &jumped, Criterion::Growth), GROWTH_CAP));
    assert!(close(value(2, &jumped, Criterion::Growth), 0.0));

    let newcomer = summary(&[(1, 10, 1), (2, 20, 3)]);
    assert!(close(value(2, &newcomer, Criterion::Growth), GROWTH_CAP));
}

#[test]
fn a_menu_without_sales_has_no_turnover_or_spoilage_figure() {
    let sales = summary(&[(2, 20, 8)]);

    assert!(close(value(1, &sales, Criterion::StockTurnover), 0.0));
    assert!(close(value(1, &sales, Criterion::SpoilageRisk), 0.0));
}
