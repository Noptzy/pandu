use chrono::{TimeZone, Utc};
use pandu_domain::StorageError;
use pandu_infrastructure::db::entities::{business, user};
use pandu_infrastructure::db::repository::account_mapper::{
    to_account, to_user, to_user_active_model,
};
use sea_orm::ActiveValue;
use uuid::Uuid;

fn stamp() -> sea_orm::prelude::DateTimeWithTimeZone {
    Utc.with_ymd_and_hms(2026, 12, 18, 9, 0, 0)
        .unwrap()
        .fixed_offset()
}

fn user_row() -> user::Model {
    user::Model {
        id: Uuid::new_v4(),
        name: "Rani Lestari".to_owned(),
        email: "Rani@Kopi.ID".to_owned(),
        password_hash: "$argon2id$v=19$m=19456,t=2,p=1$c2FsdA$aGFzaA".to_owned(),
        created_at: stamp(),
        updated_at: stamp(),
    }
}

fn business_row(owner_id: Uuid) -> business::Model {
    business::Model {
        id: Uuid::new_v4(),
        owner_id,
        name: "Kopi Senja".to_owned(),
        stage: None,
        area_id: None,
        fnb_type: None,
        customers: None,
        price_range: None,
        created_at: stamp(),
        updated_at: stamp(),
    }
}

fn value<T: Clone + Into<sea_orm::Value>>(active: ActiveValue<T>) -> T {
    active.unwrap()
}

#[test]
fn a_user_row_and_its_business_become_one_account() {
    let user = user_row();
    let business = business_row(user.id);

    let account = to_account((user.clone(), Some(business.clone()))).unwrap();

    assert_eq!(account.user.id(), user.id);
    assert_eq!(account.user.email().as_str(), "Rani@Kopi.ID");
    assert_eq!(account.user.name().first_name(), "Rani");
    assert_eq!(account.user.password_hash().as_str(), user.password_hash);
    assert_eq!(account.business.id(), business.id);
    assert_eq!(account.business.owner_id(), user.id);
}

#[test]
fn a_user_without_a_business_is_corrupt() {
    let result = to_account((user_row(), None));

    assert!(matches!(result, Err(StorageError::Corrupt(_))));
}

#[test]
fn unreadable_user_rows_are_corrupt_without_leaking_their_values() {
    for broken in [
        user::Model {
            name: "A".to_owned(),
            ..user_row()
        },
        user::Model {
            email: "bukan-email".to_owned(),
            ..user_row()
        },
        user::Model {
            password_hash: "  ".to_owned(),
            ..user_row()
        },
    ] {
        let StorageError::Corrupt(reason) = to_user(&broken).unwrap_err() else {
            panic!("expected corrupt");
        };
        assert!(!reason.contains("bukan-email"));
    }
}

#[test]
fn writing_a_user_keeps_the_email_as_given_and_stores_the_hash_only() {
    let model = user_row();
    let user = to_user(&model).unwrap();

    let active = to_user_active_model(&user);

    assert_eq!(value(active.id), model.id);
    assert_eq!(value(active.email), "Rani@Kopi.ID");
    assert_eq!(value(active.password_hash), model.password_hash);
    assert_eq!(value(active.name), "Rani Lestari");
}
