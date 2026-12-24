use pandu_application::production::PriorityReport;
use pandu_domain::menu::Unit;
use pandu_domain::production::{PriorityLine, ProductionNote, WeightSetting};
use pandu_presentation::production::dto::PriorityResponse;
use uuid::Uuid;

#[test]
fn a_line_without_sales_carries_its_note_and_six_zero_shares() {
    let report = PriorityReport {
        plan_date: "2026-12-19".parse().unwrap(),
        setting: WeightSetting::default(),
        sales_rows: 0,
        items: vec![PriorityLine {
            rank: 1,
            menu_item_id: Uuid::from_u128(1),
            name: "Cappuccino".to_owned(),
            unit: Unit::Portion,
            score: 0.0,
            contributions: [0.0; 6],
            stock: 2,
            daily_sales: 0.0,
            quantity: 0,
            note: Some(ProductionNote::NoSalesYet),
        }],
    };

    let value = serde_json::to_value(PriorityResponse::from(&report)).unwrap();

    assert_eq!(value["items"][0]["note"], "Belum ada data penjualan");
    assert_eq!(value["items"][0]["unit"], "porsi");
    assert_eq!(value["items"][0]["contributions"][5]["criterion"], "basi");
    assert_eq!(value["items"][0]["contributions"][0]["weight"], 35);
    assert_eq!(value["periodDays"], 30);
    assert_eq!(value["totalQuantity"], 0);
}
