use pandu_domain::production::{
    MAX_INPUT, ProductionDecision, ProductionInput, ProductionNote, QuantityError, QuantityField,
};

fn decide(units_sold: i64, window_days: i64, stock: i64, shelf_life: i64) -> ProductionDecision {
    ProductionInput::new(units_sold, window_days, stock, shelf_life)
        .expect("sample input is valid")
        .decide()
}

#[test]
fn negative_inputs_are_rejected_with_their_field() {
    let cases = [
        (
            ProductionInput::new(-1, 30, 0, 1),
            QuantityField::UnitsSold,
            -1,
        ),
        (ProductionInput::new(1, 30, -5, 1), QuantityField::Stock, -5),
        (
            ProductionInput::new(1, -30, 0, 1),
            QuantityField::WindowDays,
            -30,
        ),
        (
            ProductionInput::new(1, 30, 0, -2),
            QuantityField::ShelfLifeDays,
            -2,
        ),
    ];
    for (result, field, value) in cases {
        assert_eq!(result, Err(QuantityError::OutOfRange { field, value }));
    }
}

#[test]
fn zero_days_and_zero_shelf_life_are_rejected() {
    assert_eq!(
        ProductionInput::new(10, 0, 0, 1),
        Err(QuantityError::OutOfRange {
            field: QuantityField::WindowDays,
            value: 0
        })
    );
    assert_eq!(
        ProductionInput::new(10, 30, 0, 0),
        Err(QuantityError::OutOfRange {
            field: QuantityField::ShelfLifeDays,
            value: 0
        })
    );
}

#[test]
fn values_above_the_limit_and_extreme_integers_are_rejected() {
    for value in [MAX_INPUT + 1, i64::MAX, i64::MIN] {
        assert_eq!(
            ProductionInput::new(value, 30, 0, 1),
            Err(QuantityError::OutOfRange {
                field: QuantityField::UnitsSold,
                value
            })
        );
    }
}

#[test]
fn the_first_invalid_field_is_the_one_reported() {
    assert_eq!(
        ProductionInput::new(-1, 0, -1, 0),
        Err(QuantityError::OutOfRange {
            field: QuantityField::UnitsSold,
            value: -1
        })
    );
}

#[test]
fn error_messages_state_the_allowed_range_in_indonesian() {
    let stock = ProductionInput::new(1, 30, -1, 1).expect_err("negative stock");
    assert_eq!(
        stock.to_string(),
        "stok bernilai -1, harus bilangan bulat dari 0 sampai 1000000000"
    );
    let shelf = ProductionInput::new(1, 30, 0, 0).expect_err("zero shelf life");
    assert_eq!(
        shelf.to_string(),
        "masa simpan bernilai 0, harus bilangan bulat dari 1 sampai 1000000000"
    );
}

#[test]
fn the_largest_allowed_inputs_do_not_overflow() {
    let all_max = decide(MAX_INPUT, MAX_INPUT, MAX_INPUT, MAX_INPUT);
    assert_eq!(all_max.quantity, 0);
    let big_need = decide(MAX_INPUT, 1, 0, MAX_INPUT);
    assert_eq!(big_need.quantity, 1_150_000_000);
    let huge_cover = decide(1, MAX_INPUT, MAX_INPUT, 1);
    assert!(matches!(
        huge_cover.note,
        Some(ProductionNote::StockOutlastsShelfLife { .. })
    ));
}

#[test]
fn quantity_and_note_never_both_appear_and_the_need_is_met_exactly() {
    for sold in 0..=40_i64 {
        for stock in 0..=60_i64 {
            for (days, shelf_life) in [(1, 1), (1, 3), (30, 1), (30, 2)] {
                let decision = decide(sold, days, stock, shelf_life);
                assert_eq!(decision.quantity > 0, decision.note.is_none());
                if decision.quantity > 0 {
                    let made = i64::from(decision.quantity);
                    assert!((stock + made) * days * 100 >= sold * 115);
                    assert!((stock + made - 1) * days * 100 < sold * 115);
                }
            }
        }
    }
}
