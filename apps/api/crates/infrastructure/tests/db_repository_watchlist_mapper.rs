use chrono::{TimeZone, Utc};
use pandu_domain::StorageError;
use pandu_domain::area::Profile;
use pandu_domain::watchlist::SavedBy;
use pandu_infrastructure::db::entities::watchlist_item;
use pandu_infrastructure::db::repository::watchlist_mapper::{to_active_model, to_item};
use sea_orm::TryIntoModel;
use uuid::Uuid;

fn row() -> watchlist_item::Model {
    watchlist_item::Model {
        id: Uuid::from_u128(1),
        business_id: Uuid::from_u128(2),
        area_id: 15,
        profile: "eatery".to_owned(),
        note: Some("Dekat kampus".to_owned()),
        saved_by: "assistant".to_owned(),
        saved_by_user: Uuid::from_u128(3),
        created_at: Utc
            .with_ymd_and_hms(2026, 12, 18, 9, 0, 0)
            .unwrap()
            .fixed_offset(),
    }
}

#[test]
fn a_row_survives_a_round_trip_with_and_without_a_note() {
    for model in [
        row(),
        watchlist_item::Model {
            note: None,
            ..row()
        },
    ] {
        let item = to_item(model.clone()).unwrap();

        assert_eq!(item.profile, Profile::Eatery);
        assert_eq!(item.saved_by, SavedBy::Assistant);
        assert_eq!(to_active_model(&item).try_into_model().unwrap(), model);
    }
}

#[test]
fn a_damaged_row_is_corrupt() {
    let damaged = [
        watchlist_item::Model {
            profile: "kopi".to_owned(),
            ..row()
        },
        watchlist_item::Model {
            saved_by: "bot".to_owned(),
            ..row()
        },
        watchlist_item::Model {
            note: Some("x".repeat(201)),
            ..row()
        },
    ];

    for model in damaged {
        assert!(matches!(to_item(model), Err(StorageError::Corrupt(_))));
    }
}
