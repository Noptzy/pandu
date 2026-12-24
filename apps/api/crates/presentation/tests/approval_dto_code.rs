use pandu_domain::approval::{ActionKind, ApprovalStatus};
use pandu_presentation::approval::dto::{ActionKindCode, ApprovalStatusCode};
use serde_json::json;

#[test]
fn every_action_kind_keeps_its_stored_name_on_the_wire() {
    for kind in ActionKind::ALL {
        let code = serde_json::to_value(ActionKindCode::from(kind)).unwrap();

        assert_eq!(code, json!(kind.as_str()));
    }
}

#[test]
fn the_three_statuses_are_lowercase_words() {
    let codes = [
        ApprovalStatus::Pending,
        ApprovalStatus::Approved,
        ApprovalStatus::Rejected,
    ]
    .map(|status| serde_json::to_value(ApprovalStatusCode::from(status)).unwrap());

    assert_eq!(
        codes,
        [json!("pending"), json!("approved"), json!("rejected")]
    );
}
