use pandu_application::watchlist::AddWatchlistCommand;
use pandu_presentation::watchlist::dto::AddWatchlistRequest;
use serde_json::json;

fn command(body: serde_json::Value) -> AddWatchlistCommand {
    serde_json::from_value::<AddWatchlistRequest>(body)
        .unwrap()
        .into()
}

#[test]
fn the_three_fields_pass_through_untouched() {
    let command = command(json!({"areaId": 4, "profile": "kopi", "note": " x "}));

    assert_eq!(command.area_id, Some(4));
    assert_eq!(command.profile, "kopi");
    assert_eq!(command.note.as_deref(), Some(" x "));
}

#[test]
fn missing_fields_become_empty_so_validation_can_name_them() {
    let command = command(json!({}));

    assert_eq!(command.area_id, None);
    assert_eq!(command.profile, "");
    assert_eq!(command.note, None);
}

#[test]
fn a_field_of_the_wrong_type_is_not_accepted() {
    let parsed = serde_json::from_value::<AddWatchlistRequest>(json!({"areaId": "empat"}));

    assert!(parsed.is_err());
}
