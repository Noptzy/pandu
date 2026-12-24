mod kitchen_support;

use chrono::NaiveDate;
use kitchen_support::menu;
use pandu_domain::menu::MenuItem;
use pandu_domain::production::{
    DailyUnits, Preset, PriorityLine, ProductionNote, SalesSummary, SalesWindow, prioritise,
};

fn summary(rows: &[(&MenuItem, u32, u64)]) -> SalesSummary {
    let today = NaiveDate::from_ymd_opt(2026, 12, 30).unwrap();
    let sales: Vec<DailyUnits> = rows
        .iter()
        .map(|(item, day, units)| DailyUnits {
            menu_item_id: item.id,
            date: NaiveDate::from_ymd_opt(2026, 12, *day).unwrap(),
            units: *units,
            rows: 1,
        })
        .collect();
    SalesWindow::ending(today).summarise(&sales)
}

fn lines(menu: &[MenuItem], summary: &SalesSummary) -> Vec<PriorityLine> {
    prioritise(menu, summary, &Preset::BestSelling.weights()).unwrap()
}

#[test]
fn an_empty_menu_gives_an_empty_list() {
    assert_eq!(lines(&[], &SalesSummary::default()), []);
}

#[test]
fn without_any_sales_every_menu_is_listed_by_name_with_nothing_to_make() {
    let menu = [
        menu(2, "teh tarik", 10_000, 3_000, 0, 1),
        menu(1, "Croffle", 18_000, 7_000, 4, 2),
    ];

    let found = lines(&menu, &SalesSummary::default());

    let names: Vec<&str> = found.iter().map(|line| line.name.as_str()).collect();
    assert_eq!(names, ["Croffle", "teh tarik"]);
    for (position, line) in found.iter().enumerate() {
        assert_eq!(line.rank, position + 1);
        assert_eq!(line.quantity, 0);
        assert!(line.score.abs() < f64::EPSILON);
        assert_eq!(line.note, Some(ProductionNote::NoSalesYet));
    }
}

#[test]
fn a_single_selling_menu_scores_full_marks_and_its_shares_add_up() {
    let menu = [menu(1, "Cappuccino", 24_000, 8_000, 2, 3)];
    let sales = summary(&[(&menu[0], 10, 10), (&menu[0], 20, 10)]);

    let found = lines(&menu, &sales);

    assert!((found[0].score - 1.0).abs() < 1e-9);
    let total: f64 = found[0].contributions.iter().sum();
    assert!((total - found[0].score).abs() < 1e-9);
    assert_eq!(found[0].quantity, 10);
    assert_eq!(found[0].note, None);
}

#[test]
fn sold_menus_come_before_unsold_ones_whatever_their_names() {
    let menu = [
        menu(1, "Air Mineral", 5_000, 2_000, 0, 30),
        menu(2, "Zuppa", 20_000, 9_000, 0, 1),
    ];
    let sales = summary(&[(&menu[1], 20, 5)]);

    let found = lines(&menu, &sales);

    assert_eq!(found[0].name, "Zuppa");
    assert_eq!(found[1].name, "Air Mineral");
    assert_eq!(found[1].rank, 2);
}

#[test]
fn stock_that_outlasts_its_shelf_life_is_not_added_to() {
    let menu = [menu(1, "Dessert Box", 30_000, 12_000, 500, 2)];
    let sales = summary(&[(&menu[0], 20, 6)]);

    let found = lines(&menu, &sales);

    assert_eq!(found[0].quantity, 0);
    assert!(matches!(
        found[0].note,
        Some(ProductionNote::StockOutlastsShelfLife { stock: 500, .. })
    ));
}

#[test]
fn identical_menus_tie_and_are_ordered_by_name() {
    let menu = [
        menu(1, "Kopi B", 24_000, 8_000, 0, 1),
        menu(2, "Kopi A", 24_000, 8_000, 0, 1),
    ];
    let sales = summary(&[(&menu[0], 20, 4), (&menu[1], 20, 4)]);

    let found = lines(&menu, &sales);

    assert_eq!(found[0].name, "Kopi A");
    assert_eq!((found[0].rank, found[1].rank), (1, 2));
}
