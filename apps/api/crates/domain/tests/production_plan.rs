mod kitchen_support;

use chrono::NaiveDate;
use kitchen_support::{instant, menu};
use pandu_domain::approval::action::ProductionLine;
use pandu_domain::menu::Unit;
use pandu_domain::production::{ProductionPlan, plan_lines};
use uuid::Uuid;

fn line(id: u128, quantity: u32) -> ProductionLine {
    ProductionLine {
        menu_item_id: Uuid::from_u128(id),
        quantity,
    }
}

#[test]
fn a_plan_keeps_the_name_and_unit_of_the_day_it_was_approved() {
    let menu = [menu(1, "Cappuccino", 24_000, 8_000, 4, 3)];

    let lines = plan_lines(&menu, &[line(1, 12)]);

    assert_eq!(lines[0].name, "Cappuccino");
    assert_eq!(lines[0].unit, Unit::Glass);
    assert_eq!(lines[0].quantity, 12);
}

#[test]
fn menus_that_no_longer_exist_are_left_out() {
    let menu = [menu(1, "Cappuccino", 24_000, 8_000, 4, 3)];

    assert_eq!(plan_lines(&menu, &[line(9, 4), line(1, 2)]).len(), 1);
    assert_eq!(plan_lines(&[], &[line(1, 2)]), []);
}

#[test]
fn the_total_does_not_overflow_with_the_largest_quantities() {
    let menu = [menu(1, "Cappuccino", 24_000, 8_000, 4, 3)];
    let plan = ProductionPlan {
        id: Uuid::from_u128(5),
        business_id: Uuid::from_u128(1),
        plan_date: NaiveDate::from_ymd_opt(2026, 12, 17).unwrap(),
        approved_at: instant(),
        lines: plan_lines(&menu, &[line(1, u32::MAX), line(1, u32::MAX)]),
    };

    assert_eq!(plan.total_quantity(), u64::from(u32::MAX) * 2);
}
