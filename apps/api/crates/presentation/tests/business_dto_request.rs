use pandu_application::business::UpdateBusinessCommand;
use pandu_presentation::business::dto::UpdateBusinessRequest;
use serde_json::json;

#[test]
fn reads_every_answer_in_camel_case_and_converts_to_a_command() {
    let request: UpdateBusinessRequest = serde_json::from_value(json!({
        "name": "Kopi Senja",
        "stage": "jalan",
        "areaId": 12,
        "fnbType": "kopi",
        "customers": ["mahasiswa"],
        "priceRange": "menengah"
    }))
    .unwrap();

    let command = UpdateBusinessCommand::from(request);

    assert_eq!(command.name, "Kopi Senja");
    assert_eq!(command.stage, "jalan");
    assert_eq!(command.area_id, Some(12));
    assert_eq!(command.fnb_type, "kopi");
    assert_eq!(command.customers, ["mahasiswa"]);
    assert_eq!(command.price_range, "menengah");
}

#[test]
fn a_null_or_missing_area_is_no_area_and_missing_answers_are_empty() {
    for value in [json!({"areaId": null}), json!({})] {
        let request: UpdateBusinessRequest = serde_json::from_value(value).unwrap();

        assert_eq!(request.area_id, None);
        assert_eq!(request.name, "");
        assert_eq!(request.stage, "");
        assert_eq!(request.customers, Vec::<String>::new());
    }
}

#[test]
fn numbers_too_big_or_the_wrong_type_are_rejected_at_the_door() {
    for value in [
        json!({"areaId": 99_999_999_999_i64}),
        json!({"areaId": "12"}),
        json!({"areaId": 1.5}),
        json!({"customers": "mahasiswa"}),
        json!({"customers": [1, 2]}),
        json!({"name": 5}),
    ] {
        assert!(
            serde_json::from_value::<UpdateBusinessRequest>(value.clone()).is_err(),
            "{value}"
        );
    }
}

#[test]
fn the_delete_request_reads_confirm_name_and_keeps_it_untouched() {
    use pandu_application::business::DeleteBusinessCommand;
    use pandu_presentation::business::dto::DeleteBusinessRequest;

    let request: DeleteBusinessRequest =
        serde_json::from_value(json!({"confirmName": "  Kopi ☕ Senja  "})).unwrap();

    assert_eq!(
        DeleteBusinessCommand::from(request).confirm_name,
        "  Kopi ☕ Senja  "
    );
}

#[test]
fn a_missing_confirm_name_is_empty_text_and_a_wrong_type_is_rejected() {
    use pandu_presentation::business::dto::DeleteBusinessRequest;

    let missing: DeleteBusinessRequest = serde_json::from_value(json!({})).unwrap();

    assert_eq!(missing.confirm_name, "");
    assert!(serde_json::from_value::<DeleteBusinessRequest>(json!({"confirmName": 7})).is_err());
    assert!(serde_json::from_value::<DeleteBusinessRequest>(json!({"confirm_name": "x"})).is_ok());
}
