mod kitchen_support;

use chrono::TimeDelta;
use kitchen_support::{instant, menu};
use pandu_domain::menu::MenuFields;

#[test]
fn a_new_item_was_created_and_updated_at_the_same_moment() {
    let item = menu(7, "Cappuccino", 24_000, 8_000, 4, 3);

    assert_eq!(item.created_at, instant());
    assert_eq!(item.updated_at, instant());
}

#[test]
fn changing_fields_keeps_the_identity_and_moves_only_the_update_time() {
    let item = menu(7, "Cappuccino", 24_000, 8_000, 4, 3);
    let later = instant() + TimeDelta::days(2);
    let fields = MenuFields {
        stock: 0,
        ..item.fields.clone()
    };

    let changed = item.changed(fields.clone(), later);

    assert_eq!(changed.id, item.id);
    assert_eq!(changed.business_id, item.business_id);
    assert_eq!(changed.created_at, item.created_at);
    assert_eq!(changed.updated_at, later);
    assert_eq!(changed.fields, fields);
}
