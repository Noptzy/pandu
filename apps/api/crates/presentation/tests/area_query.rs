use pandu_presentation::{
    area::query::{CompareQuery, ProfileQuery},
    problem::ApiError,
};
use serde_json::json;

fn profile_query(value: serde_json::Value) -> ProfileQuery {
    serde_json::from_value(value).expect("deserializes")
}

fn compare_query(value: serde_json::Value) -> CompareQuery {
    serde_json::from_value(value).expect("deserializes")
}

fn issue_codes(error: ApiError) -> Vec<(String, String)> {
    match error {
        ApiError::Invalid(issues) => issues
            .into_iter()
            .map(|issue| (issue.location, issue.code))
            .collect(),
        other => panic!("validation error expected, got {other:?}"),
    }
}

#[test]
fn a_profile_is_passed_through_untouched_for_the_use_case_to_judge() {
    for value in ["coffee", "tea", "", " coffee ", "COFFEE"] {
        let profile = profile_query(json!({ "profile": value })).into_profile();

        assert_eq!(profile.unwrap(), value);
    }
}

#[test]
fn a_missing_profile_is_a_required_issue_on_query_profile() {
    let error = profile_query(json!({})).into_profile().unwrap_err();

    assert_eq!(
        issue_codes(error),
        [("query.profile".to_owned(), "REQUIRED".to_owned())]
    );
}

#[test]
fn a_compare_request_keeps_the_ids_in_the_given_order() {
    let request = compare_query(json!({ "ids": "30,10, 1", "profile": "eatery" }))
        .into_request()
        .unwrap();

    assert_eq!(request.ids, [30, 10, 1]);
    assert_eq!(request.profile, "eatery");
}

#[test]
fn an_empty_ids_value_is_an_empty_list_for_the_use_case_to_count() {
    for ids in ["", "   "] {
        let request = compare_query(json!({ "ids": ids, "profile": "coffee" }))
            .into_request()
            .unwrap();

        assert_eq!(request.ids, Vec::<i16>::new());
    }
}

#[test]
fn missing_members_are_reported_together_in_ids_then_profile_order() {
    let error = compare_query(json!({})).into_request().err().unwrap();

    assert_eq!(
        issue_codes(error),
        [
            ("query.ids".to_owned(), "REQUIRED".to_owned()),
            ("query.profile".to_owned(), "REQUIRED".to_owned())
        ]
    );
}

#[test]
fn a_bad_id_and_a_missing_profile_are_reported_together() {
    let error = compare_query(json!({ "ids": "1,x" }))
        .into_request()
        .err()
        .unwrap();

    assert_eq!(
        issue_codes(error),
        [
            ("query.ids".to_owned(), "INVALID_ID".to_owned()),
            ("query.profile".to_owned(), "REQUIRED".to_owned())
        ]
    );
}

#[test]
fn only_the_first_bad_id_is_reported() {
    let error = compare_query(json!({ "ids": "x,y,-1", "profile": "coffee" }))
        .into_request()
        .err()
        .unwrap();

    assert_eq!(issue_codes(error).len(), 1);
}

#[test]
fn separators_other_than_a_comma_make_ids_invalid() {
    for ids in ["1;2", "1|2", "1 2", "1-2", "[1,2]", "1,2,,"] {
        let error = compare_query(json!({ "ids": ids, "profile": "coffee" }))
            .into_request()
            .err()
            .unwrap();

        assert_eq!(issue_codes(error)[0].1, "INVALID_ID", "{ids}");
    }
}

#[test]
fn ten_thousand_ids_are_parsed_without_trouble() {
    let ids = vec!["1"; 10_000].join(",");

    let request = compare_query(json!({ "ids": ids, "profile": "coffee" }))
        .into_request()
        .unwrap();

    assert_eq!(request.ids.len(), 10_000);
}

#[test]
fn parameters_the_endpoints_do_not_take_are_refused() {
    let extra = json!({ "profile": "coffee", "ids": "1,2", "sort": "name" });
    assert!(serde_json::from_value::<CompareQuery>(extra).is_err());
    let typo = json!({ "profile": "coffee", "profil": "eatery" });
    assert!(serde_json::from_value::<ProfileQuery>(typo).is_err());
}
