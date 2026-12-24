use pandu_application::production::PriorityReport;
use pandu_domain::production::{PriorityLine, WeightSetting};
use pandu_testkit::kitchen_world::day;

fn line(quantity: u32) -> PriorityLine {
    PriorityLine {
        rank: 1,
        menu_item_id: uuid::Uuid::from_u128(1),
        name: "Cappuccino".to_owned(),
        unit: pandu_domain::menu::Unit::Glass,
        score: 1.0,
        contributions: [0.0; 6],
        stock: 0,
        daily_sales: 1.0,
        quantity,
        note: None,
    }
}

#[test]
fn the_total_adds_every_line_without_overflowing() {
    let report = PriorityReport {
        plan_date: day("2026-12-19"),
        setting: WeightSetting::default(),
        sales_rows: 2,
        items: vec![line(u32::MAX), line(u32::MAX)],
    };

    assert_eq!(report.total_quantity(), u64::from(u32::MAX) * 2);
}
