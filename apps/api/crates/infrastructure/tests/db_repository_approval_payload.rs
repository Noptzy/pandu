use chrono::NaiveDate;
use pandu_domain::StorageError;
use pandu_domain::approval::{ApprovalAction, ProductionLine};
use pandu_domain::area::Profile;
use pandu_infrastructure::db::repository::approval_payload::{decode_action, encode_action};
use serde_json::json;
use uuid::Uuid;

fn every_action() -> Vec<ApprovalAction> {
    vec![
        ApprovalAction::SaveWatchlist {
            area_id: 7,
            profile: Profile::Eatery,
        },
        ApprovalAction::SaveProductionPlan {
            plan_date: NaiveDate::from_ymd_opt(2026, 12, 19).expect("valid date"),
            lines: vec![ProductionLine {
                menu_item_id: Uuid::from_u128(1),
                quantity: 12,
            }],
        },
        ApprovalAction::DeleteDuplicateSales {
            sale_ids: vec![Uuid::from_u128(2), Uuid::from_u128(3)],
        },
    ]
}

#[test]
fn every_action_survives_being_stored_and_read_back() {
    for action in every_action() {
        let read = decode_action(action.kind().as_str(), encode_action(&action)).unwrap();

        assert_eq!(read, action);
    }
}

#[test]
fn stored_keys_are_camel_case() {
    let stored: Vec<_> = every_action().iter().map(encode_action).collect();

    assert_eq!(stored[0], json!({ "areaId": 7, "profile": "eatery" }));
    assert_eq!(stored[1]["lines"][0]["quantity"], 12);
    assert!(stored[1]["lines"][0]["menuItemId"].is_string());
    assert_eq!(stored[2]["saleIds"].as_array().unwrap().len(), 2);
}

#[test]
fn anything_unreadable_is_reported_as_corrupt() {
    let cases = [
        ("hapus_semua", json!({})),
        (
            "save_watchlist",
            json!({ "areaId": -1, "profile": "coffee" }),
        ),
        ("save_watchlist", json!({ "areaId": 1, "profile": "bakso" })),
        ("save_production_plan", json!({ "lines": [] })),
        ("save_production_plan", json!(null)),
        ("delete_duplicate_sales", json!({ "saleIds": [] })),
        ("delete_duplicate_sales", json!({ "saleIds": ["x"] })),
    ];

    for (kind, payload) in cases {
        let read = decode_action(kind, payload.clone());

        assert!(
            matches!(read, Err(StorageError::Corrupt(_))),
            "{kind} {payload}"
        );
    }
}
