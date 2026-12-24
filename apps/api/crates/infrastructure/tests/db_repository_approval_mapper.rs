use chrono::{TimeZone, Utc};
use pandu_domain::StorageError;
use pandu_domain::approval::ApprovalStatus;
use pandu_infrastructure::db::entities::approval;
use pandu_infrastructure::db::repository::approval_mapper::{to_active_model, to_record};
use sea_orm::{IntoActiveModel, TryIntoModel};
use serde_json::json;
use uuid::Uuid;

fn row() -> approval::Model {
    let stamp = Utc
        .with_ymd_and_hms(2026, 12, 18, 9, 0, 0)
        .unwrap()
        .fixed_offset();
    approval::Model {
        id: Uuid::from_u128(1),
        business_id: Uuid::from_u128(2),
        kind: "save_watchlist".to_owned(),
        payload: json!({ "areaId": 3, "profile": "coffee" }),
        title: "Simpan".to_owned(),
        description: "Menunggu".to_owned(),
        details: json!([{ "label": "Area", "value": "Coblong" }]),
        status: "pending".to_owned(),
        requested_at: stamp,
        decided_by: None,
        decided_at: None,
        executed_at: None,
    }
}

fn decided(status: &str) -> approval::Model {
    let row = row();
    approval::Model {
        status: status.to_owned(),
        decided_by: Some(Uuid::from_u128(9)),
        decided_at: Some(row.requested_at),
        executed_at: (status == "approved").then_some(row.requested_at),
        ..row
    }
}

fn is_corrupt(model: approval::Model) -> bool {
    matches!(to_record(model, None), Err(StorageError::Corrupt(_)))
}

#[test]
fn every_status_survives_a_round_trip_through_the_row() {
    for (model, status) in [
        (row(), ApprovalStatus::Pending),
        (decided("approved"), ApprovalStatus::Approved),
        (decided("rejected"), ApprovalStatus::Rejected),
    ] {
        let record = to_record(model.clone(), None).unwrap();
        let back = to_active_model(&record).unwrap();

        assert_eq!(record.approval.status(), status);
        assert_eq!(back.try_into_model().unwrap(), model);
    }
}

#[test]
fn the_decider_name_is_carried_next_to_the_record() {
    let record = to_record(decided("approved"), Some("Rani".to_owned())).unwrap();

    assert_eq!(record.decided_by_name.as_deref(), Some("Rani"));
    assert_eq!(record.summary.details[0].value, "Coblong");
}

#[test]
fn a_damaged_row_is_corrupt_instead_of_guessed_at() {
    assert!(is_corrupt(approval::Model {
        status: "selesai".to_owned(),
        ..row()
    }));
    assert!(is_corrupt(approval::Model {
        decided_by: None,
        ..decided("approved")
    }));
    assert!(is_corrupt(approval::Model {
        decided_at: None,
        ..decided("rejected")
    }));
    assert!(is_corrupt(approval::Model {
        details: json!({ "label": "x" }),
        ..row()
    }));
    assert!(is_corrupt(approval::Model {
        payload: json!({}),
        ..row()
    }));
    assert_eq!(row().into_active_model().try_into_model().unwrap(), row());
}
