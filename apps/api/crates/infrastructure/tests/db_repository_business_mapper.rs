use chrono::{TimeZone, Utc};
use pandu_domain::StorageError;
use pandu_domain::business::{
    Business, BusinessStage, CustomerSegment, FnbType, PriceRange, WelcomeProfile,
};
use pandu_infrastructure::db::entities::business;
use pandu_infrastructure::db::repository::business_mapper::to_business;
use serde_json::json;
use uuid::Uuid;

fn row() -> business::Model {
    let stamp = Utc
        .with_ymd_and_hms(2026, 12, 18, 9, 0, 0)
        .unwrap()
        .fixed_offset();
    business::Model {
        id: Uuid::new_v4(),
        owner_id: Uuid::new_v4(),
        name: "Kopi Senja".to_owned(),
        stage: None,
        area_id: None,
        fnb_type: None,
        customers: None,
        price_range: None,
        created_at: stamp,
        updated_at: stamp,
    }
}

fn complete() -> business::Model {
    business::Model {
        stage: Some("jalan".to_owned()),
        area_id: Some(12),
        fnb_type: Some("kopi".to_owned()),
        customers: Some(json!(["mahasiswa", "keluarga"])),
        price_range: Some("menengah".to_owned()),
        ..row()
    }
}

fn is_corrupt(result: Result<Business, StorageError>) -> bool {
    result.is_err_and(|error| matches!(error, StorageError::Corrupt(_)))
}

#[test]
fn a_blank_row_is_a_business_with_no_answers() {
    let business = to_business(&row()).unwrap();

    assert_eq!(business.name().as_str(), "Kopi Senja");
    assert_eq!(business.profile(), &WelcomeProfile::default());
    assert!(!business.has_completed_welcome());
}

#[test]
fn a_complete_row_maps_every_answer() {
    let business = to_business(&complete()).unwrap();

    let profile = business.profile();
    assert_eq!(profile.stage, Some(BusinessStage::Operating));
    assert_eq!(profile.current_area, Some(12));
    assert_eq!(profile.fnb_type, Some(FnbType::CoffeeShop));
    assert_eq!(profile.price_range, Some(PriceRange::Mid));
    assert_eq!(
        profile
            .customers
            .as_ref()
            .unwrap()
            .iter()
            .collect::<Vec<_>>(),
        vec![&CustomerSegment::Students, &CustomerSegment::Families]
    );
    assert!(business.has_completed_welcome());
}

#[test]
fn an_empty_customer_array_differs_from_no_answer() {
    let answered = business::Model {
        customers: Some(json!([])),
        ..row()
    };

    assert_eq!(
        to_business(&answered)
            .unwrap()
            .profile()
            .customers
            .as_ref()
            .map(std::collections::BTreeSet::len),
        Some(0)
    );
    assert_eq!(to_business(&row()).unwrap().profile().customers, None);
}

#[test]
fn rows_the_domain_would_never_write_are_corrupt() {
    for broken in [
        business::Model {
            name: " ".to_owned(),
            ..row()
        },
        business::Model {
            stage: Some("Baru".to_owned()),
            ..row()
        },
        business::Model {
            area_id: Some(-1),
            ..row()
        },
        business::Model {
            fnb_type: Some("alien".to_owned()),
            ..row()
        },
        business::Model {
            price_range: Some(String::new()),
            ..row()
        },
        business::Model {
            customers: Some(json!({"a": 1})),
            ..row()
        },
        business::Model {
            customers: Some(json!([1, 2])),
            ..row()
        },
        business::Model {
            customers: Some(json!(["alien"])),
            ..row()
        },
    ] {
        assert!(is_corrupt(to_business(&broken)), "{broken:?}");
    }
}

#[test]
fn the_database_never_sees_the_corrupt_reason_text() {
    let StorageError::Corrupt(reason) = to_business(&business::Model {
        stage: Some("rahasia-aneh".to_owned()),
        ..row()
    })
    .unwrap_err() else {
        panic!("expected corrupt");
    };

    assert!(!reason.contains("rahasia-aneh"));
}
