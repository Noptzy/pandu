use pandu_domain::menu::{Category, MenuFieldError, MenuFields, MenuInput, Unit};

fn input() -> MenuInput {
    MenuInput {
        name: Some("Cappuccino".to_owned()),
        price: Some(24_000),
        cost: Some(8_500),
        stock: Some(6),
        shelf_life_days: Some(1),
        ..MenuInput::default()
    }
}

fn errors_of(input: &MenuInput) -> Vec<MenuFieldError> {
    MenuFields::check(input).expect_err("the input is invalid")
}

#[test]
fn a_menu_without_category_or_unit_gets_the_defaults_and_a_trimmed_name() {
    let fields = MenuFields::check(&MenuInput {
        name: Some("  Cappuccino  ".to_owned()),
        ..input()
    })
    .unwrap();

    assert_eq!(fields.name, "Cappuccino");
    assert_eq!(fields.category, Category::Other);
    assert_eq!(fields.unit, Unit::Portion);
    assert_eq!(fields.margin(), 15_500);
}

#[test]
fn an_empty_form_reports_every_required_field_at_once() {
    assert_eq!(
        errors_of(&MenuInput::default()),
        [
            MenuFieldError::NameRequired,
            MenuFieldError::PriceInvalid,
            MenuFieldError::CostInvalid,
            MenuFieldError::StockInvalid,
            MenuFieldError::ShelfLifeInvalid,
        ]
    );
}

#[test]
fn names_are_limited_by_characters_not_bytes_and_refuse_control_characters() {
    let named = |name: &str| MenuInput {
        name: Some(name.to_owned()),
        ..input()
    };

    assert_eq!(errors_of(&named("   ")), [MenuFieldError::NameRequired]);
    assert_eq!(errors_of(&named("é")), [MenuFieldError::NameTooShort]);
    assert_eq!(errors_of(&named("Es\tKopi")), [MenuFieldError::NameInvalid]);
    assert!(MenuFields::check(&named(&"é".repeat(80))).is_ok());
    assert_eq!(
        errors_of(&named(&"é".repeat(81))),
        [MenuFieldError::NameTooLong]
    );
}

#[test]
fn money_stock_and_shelf_life_accept_their_limits_and_nothing_beyond() {
    let limits = MenuInput {
        price: Some(1_000_000_000),
        cost: Some(1_000_000_000),
        stock: Some(0),
        shelf_life_days: Some(3_650),
        ..input()
    };
    assert!(MenuFields::check(&limits).is_ok());

    let beyond = MenuInput {
        price: Some(1_000_000_001),
        cost: Some(0),
        stock: Some(-1),
        shelf_life_days: Some(0),
        ..input()
    };
    assert_eq!(
        errors_of(&beyond),
        [
            MenuFieldError::PriceInvalid,
            MenuFieldError::CostInvalid,
            MenuFieldError::StockInvalid,
            MenuFieldError::ShelfLifeInvalid,
        ]
    );
}

#[test]
fn selling_below_cost_is_refused() {
    let loss = MenuInput {
        cost: Some(24_001),
        ..input()
    };

    assert_eq!(errors_of(&loss), [MenuFieldError::CostAbovePrice]);
}

#[test]
fn unknown_categories_and_units_are_refused_instead_of_defaulted() {
    let odd = MenuInput {
        category: Some("barang".to_owned()),
        unit: Some("liter".to_owned()),
        ..input()
    };

    assert_eq!(
        errors_of(&odd),
        [MenuFieldError::CategoryUnknown, MenuFieldError::UnitUnknown]
    );
}

#[test]
fn a_partial_change_keeps_everything_it_does_not_mention() {
    let current = MenuFields::check(&MenuInput {
        category: Some("minuman".to_owned()),
        unit: Some("gelas".to_owned()),
        ..input()
    })
    .unwrap();
    let change = MenuInput {
        stock: Some(0),
        ..MenuInput::default()
    };

    let merged = MenuFields::check(&change.over(&current)).unwrap();

    assert_eq!(
        merged,
        MenuFields {
            stock: 0,
            ..current
        }
    );
}
