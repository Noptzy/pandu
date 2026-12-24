use chrono::{TimeZone, Utc};
use pandu_domain::StorageError;
use pandu_domain::business::{Business, BusinessName, WelcomeProfile};
use pandu_infrastructure::db::entities::business;
use pandu_infrastructure::db::repository::business_mapper::{to_active_model, to_business};
use sea_orm::ActiveValue;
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

fn value<T: Clone + Into<sea_orm::Value>>(active: ActiveValue<T>) -> T {
    active.unwrap()
}

#[test]
fn writing_a_business_back_keeps_every_answer() {
    let original = to_business(&complete()).unwrap();

    let active = to_active_model(&original).unwrap();

    assert_eq!(value(active.id), original.id());
    assert_eq!(value(active.owner_id), original.owner_id());
    assert_eq!(value(active.name), "Kopi Senja");
    assert_eq!(value(active.stage), Some("jalan".to_owned()));
    assert_eq!(value(active.area_id), Some(12));
    assert_eq!(value(active.fnb_type), Some("kopi".to_owned()));
    assert_eq!(
        value(active.customers),
        Some(json!(["mahasiswa", "keluarga"]))
    );
    assert_eq!(value(active.price_range), Some("menengah".to_owned()));
}

#[test]
fn a_blank_business_writes_null_columns_not_empty_strings() {
    let blank = Business::create(
        Uuid::new_v4(),
        Uuid::new_v4(),
        BusinessName::parse("Warung Budi").unwrap(),
        Utc::now(),
    );

    let active = to_active_model(&blank).unwrap();

    assert_eq!(value(active.stage), None);
    assert_eq!(value(active.area_id), None);
    assert_eq!(value(active.customers), None);
}

#[test]
fn an_area_too_large_for_the_column_is_refused_before_writing() {
    let mut business = to_business(&row()).unwrap();
    business.update_profile(
        WelcomeProfile {
            current_area: Some(u16::MAX),
            ..WelcomeProfile::default()
        },
        Utc::now(),
    );

    assert!(matches!(
        to_active_model(&business),
        Err(StorageError::Corrupt(_))
    ));
}
