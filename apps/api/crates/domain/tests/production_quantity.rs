use pandu_domain::production::{
    ProductionDecision, ProductionInput, ProductionNote, SAFETY_BUFFER_PERCENT,
};

const WINDOW_DAYS: i64 = 30;

const MENU: [(&str, i64, i64, i64); 8] = [
    ("Es Kopi Susu", 38, 4, 1),
    ("Rice Bowl Ayam", 32, 6, 1),
    ("Seblak", 26, 0, 1),
    ("Es Kopi Aren", 14, 30, 2),
    ("Pisang Goreng Keju", 17, 2, 1),
    ("Croffle", 19, 4, 2),
    ("Dimsum Ayam", 18, 46, 2),
    ("Dessert Box", 6, 12, 3),
];

fn decide(units_sold: i64, window_days: i64, stock: i64, shelf_life: i64) -> ProductionDecision {
    ProductionInput::new(units_sold, window_days, stock, shelf_life)
        .expect("sample input is valid")
        .decide()
}

fn decide_menu(name: &str) -> ProductionDecision {
    let (_, per_day, stock, shelf_life) = MENU
        .iter()
        .find(|row| row.0 == name)
        .expect("menu exists in the prototype sample");
    decide(per_day * WINDOW_DAYS, WINDOW_DAYS, *stock, *shelf_life)
}

fn quantity_of(name: &str) -> u32 {
    decide_menu(name).quantity
}

#[test]
fn the_safety_buffer_is_fifteen_percent() {
    assert_eq!(SAFETY_BUFFER_PERCENT, 15);
}

#[test]
fn seblak_pisang_goreng_and_croffle_match_the_prototype_quantities() {
    assert_eq!(quantity_of("Seblak"), 30);
    assert_eq!(quantity_of("Pisang Goreng Keju"), 18);
    assert_eq!(quantity_of("Croffle"), 18);
    assert_eq!(decide_menu("Seblak").note, None);
}

#[test]
fn es_kopi_aren_dimsum_and_dessert_box_are_not_made_like_the_prototype() {
    for name in ["Es Kopi Aren", "Dimsum Ayam", "Dessert Box"] {
        assert_eq!(quantity_of(name), 0, "{name}");
    }
}

#[test]
fn the_two_hand_set_prototype_quantities_follow_the_rule_instead() {
    assert_eq!(quantity_of("Es Kopi Susu"), 40);
    assert_eq!(quantity_of("Rice Bowl Ayam"), 31);
}

#[test]
fn dimsum_gets_the_prototype_risk_note() {
    let note = decide_menu("Dimsum Ayam").note.expect("a note is given");
    assert_eq!(note.text(), "Stok 46 cukup 2,6 hari, masa simpan 2 hari");
}

#[test]
fn stock_that_is_enough_gets_the_prototype_note() {
    for name in ["Es Kopi Aren", "Dessert Box"] {
        let note = decide_menu(name).note.expect("a note is given");
        assert_eq!(note, ProductionNote::StockStillEnough, "{name}");
    }
}

#[test]
fn a_menu_that_is_made_has_no_note() {
    for name in ["Es Kopi Susu", "Rice Bowl Ayam", "Pisang Goreng Keju"] {
        assert_eq!(decide_menu(name).note, None, "{name}");
    }
}

#[test]
fn exact_multiples_are_not_pushed_up_by_rounding_noise() {
    assert_eq!(decide(20, 1, 0, 1).quantity, 23);
    assert_eq!(decide(200, 10, 0, 1).quantity, 23);
    assert_eq!(decide(100, 1, 0, 1).quantity, 115);
}

#[test]
fn a_fractional_daily_rate_rounds_the_need_up() {
    assert_eq!(decide(7, 3, 0, 1).quantity, 3);
    assert_eq!(decide(1, 30, 0, 1).quantity, 1);
}

#[test]
fn stock_is_subtracted_from_the_need() {
    assert_eq!(decide(20, 1, 0, 1).quantity, 23);
    assert_eq!(decide(20, 1, 10, 1).quantity, 13);
    assert_eq!(decide(20, 1, 22, 1).quantity, 1);
}

#[test]
fn stock_equal_to_the_need_makes_nothing() {
    let decision = decide(20, 1, 23, 2);
    assert_eq!(decision.quantity, 0);
    assert_eq!(decision.note, Some(ProductionNote::StockStillEnough));
}

#[test]
fn stock_above_what_sells_before_the_shelf_life_ends_makes_nothing_and_warns() {
    let decision = decide(100, 1, 300, 2);
    assert_eq!(decision.quantity, 0);
    assert_eq!(
        decision.note,
        Some(ProductionNote::StockOutlastsShelfLife {
            stock: 300,
            cover_tenths: 30,
            shelf_life_days: 2
        })
    );
}

#[test]
fn the_shelf_life_check_allows_the_fifteen_percent_buffer_exactly() {
    let at_limit = decide(100, 1, 115, 1);
    assert_eq!(at_limit.note, Some(ProductionNote::StockStillEnough));
    let past_limit = decide(100, 1, 116, 1);
    assert_eq!(
        past_limit.note,
        Some(ProductionNote::StockOutlastsShelfLife {
            stock: 116,
            cover_tenths: 12,
            shelf_life_days: 1
        })
    );
    assert_eq!(decide(100, 1, 114, 1).quantity, 1);
}

#[test]
fn cover_days_round_half_up_to_one_decimal() {
    let decision = decide(20, 1, 51, 2);
    assert_eq!(
        decision.note.expect("a note is given").text(),
        "Stok 51 cukup 2,6 hari, masa simpan 2 hari"
    );
}

#[test]
fn zero_sales_make_nothing_whatever_the_stock() {
    for stock in [0, 1, 500] {
        let decision = decide(0, WINDOW_DAYS, stock, 2);
        assert_eq!(decision.quantity, 0);
        assert_eq!(decision.note, Some(ProductionNote::NoSalesYet));
    }
}

#[test]
fn zero_stock_makes_the_whole_need() {
    assert_eq!(decide(17 * 30, 30, 0, 1).quantity, 20);
}

#[test]
fn a_single_sale_with_stock_left_over_warns_about_the_shelf_life() {
    let decision = decide(1, 30, 1, 1);
    assert_eq!(decision.quantity, 0);
    assert!(matches!(
        decision.note,
        Some(ProductionNote::StockOutlastsShelfLife { .. })
    ));
}
