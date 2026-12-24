use chrono::{TimeZone, Utc};
use pandu_application::approval::ApprovalView;
use pandu_domain::approval::{ActionKind, ApprovalAction, ApprovalStatus, Detail};
use pandu_presentation::approval::dto::ApprovalResponse;
use serde_json::{Value, json};
use uuid::Uuid;

fn view() -> ApprovalView {
    ApprovalView {
        id: Uuid::from_u128(1),
        kind: ActionKind::SaveWatchlist,
        action: ApprovalAction::DeleteDuplicateSales {
            sale_ids: vec![Uuid::from_u128(2)],
        },
        status: ApprovalStatus::Pending,
        title: "Simpan Coblong".to_owned(),
        description: "Menunggu".to_owned(),
        details: vec![Detail {
            label: "Area".to_owned(),
            value: "Coblong".to_owned(),
        }],
        requested_at: Utc.with_ymd_and_hms(2026, 12, 18, 9, 0, 0).unwrap(),
        decided_at: None,
        decided_by_name: None,
    }
}

#[test]
fn a_pending_request_keeps_the_empty_decision_fields_as_null() {
    let body = serde_json::to_value(ApprovalResponse::from(&view())).unwrap();

    assert_eq!(body["requestedAt"], "2026-12-18T09:00:00Z");
    assert_eq!(body["decidedAt"], Value::Null);
    assert_eq!(body["decidedByName"], Value::Null);
    assert_eq!(
        body["details"],
        json!([{ "label": "Area", "value": "Coblong" }])
    );
    assert_eq!(body.as_object().unwrap().len(), 9);
}

#[test]
fn a_decided_request_names_who_decided_and_when() {
    let decided = ApprovalView {
        status: ApprovalStatus::Rejected,
        decided_at: Some(Utc.with_ymd_and_hms(2026, 12, 18, 10, 0, 0).unwrap()),
        decided_by_name: Some("Rani Lestari".to_owned()),
        ..view()
    };

    let body = serde_json::to_value(ApprovalResponse::from(&decided)).unwrap();

    assert_eq!(body["status"], "rejected");
    assert_eq!(body["decidedAt"], "2026-12-18T10:00:00Z");
    assert_eq!(body["decidedByName"], "Rani Lestari");
}
