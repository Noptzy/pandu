#![cfg(feature = "integration")]

#[path = "common/seeded.rs"]
mod seeded;

use std::collections::BTreeSet;

use pandu_domain::business::{
    Business, BusinessName, BusinessStage, CustomerSegment, FnbType, PriceRange, WelcomeProfile,
};
use pandu_domain::business::{BusinessRepository, BusinessWriteError};
use pandu_domain::user::UserRepository;
use pandu_infrastructure::db::repository::{SeaOrmBusinessRepository, SeaOrmUserRepository};
use pandu_testkit::{TestPostgres, sample_account};
use seeded::seeded_postgres;
use uuid::Uuid;

async fn world() -> (
    TestPostgres,
    SeaOrmUserRepository,
    SeaOrmBusinessRepository,
    Business,
) {
    let postgres = seeded_postgres().await;
    let users = SeaOrmUserRepository::new(postgres.connection.clone());
    let businesses = SeaOrmBusinessRepository::new(postgres.connection.clone());
    let account = sample_account("rani@kopi.id", "Kopi Senja");
    users.register(&account).await.unwrap();
    (postgres, users, businesses, account.business)
}

fn answered(area: Option<u16>) -> WelcomeProfile {
    WelcomeProfile {
        stage: Some(BusinessStage::Operating),
        current_area: area,
        fnb_type: Some(FnbType::CoffeeShop),
        customers: Some(BTreeSet::from([
            CustomerSegment::Students,
            CustomerSegment::Tourists,
        ])),
        price_range: Some(PriceRange::Premium),
    }
}

#[tokio::test]
async fn finds_the_business_of_its_owner_only() {
    let (_postgres, users, businesses, business) = world().await;
    let other = sample_account("budi@warung.id", "Warung Budi");
    users.register(&other).await.unwrap();

    let mine = businesses
        .find_by_owner(business.owner_id())
        .await
        .unwrap()
        .unwrap();
    let theirs = businesses
        .find_by_owner(other.user.id())
        .await
        .unwrap()
        .unwrap();

    assert_eq!(mine.name().as_str(), "Kopi Senja");
    assert_eq!(theirs.name().as_str(), "Warung Budi");
    assert!(
        businesses
            .find_by_owner(Uuid::new_v4())
            .await
            .unwrap()
            .is_none()
    );
}

#[tokio::test]
async fn saves_the_name_and_every_answer() {
    let (_postgres, _users, businesses, mut business) = world().await;
    business.rename(
        BusinessName::parse("Kopi Senja Baru").unwrap(),
        business.updated_at(),
    );
    business.update_profile(answered(Some(12)), business.updated_at());

    businesses.update(&business).await.unwrap();

    let stored = businesses
        .find_by_owner(business.owner_id())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(stored.name().as_str(), "Kopi Senja Baru");
    assert_eq!(stored.profile(), &answered(Some(12)));
    assert!(stored.has_completed_welcome());
}

#[tokio::test]
async fn no_customers_and_no_answer_stay_different() {
    let (_postgres, _users, businesses, mut business) = world().await;
    let mut profile = answered(Some(0));
    profile.customers = Some(BTreeSet::new());
    business.update_profile(profile, business.updated_at());
    businesses.update(&business).await.unwrap();

    let stored = businesses
        .find_by_owner(business.owner_id())
        .await
        .unwrap()
        .unwrap();

    assert_eq!(stored.profile().customers, Some(BTreeSet::new()));
}

#[tokio::test]
async fn an_area_the_database_does_not_have_is_unknown_and_changes_nothing() {
    let (_postgres, _users, businesses, mut business) = world().await;
    for area in [30, 500, 32_767] {
        business.update_profile(answered(Some(area)), business.updated_at());

        assert_eq!(
            businesses.update(&business).await,
            Err(BusinessWriteError::UnknownArea)
        );
    }
    let stored = businesses
        .find_by_owner(business.owner_id())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(stored.profile(), &WelcomeProfile::default());
}

#[tokio::test]
async fn updating_a_business_that_does_not_exist_is_missing() {
    let (_postgres, _users, businesses, _business) = world().await;
    let ghost = sample_account("hantu@kopi.id", "Kedai Hantu").business;

    assert_eq!(
        businesses.update(&ghost).await,
        Err(BusinessWriteError::Missing)
    );
}

#[tokio::test]
async fn one_owners_update_never_touches_another_business() {
    let (_postgres, users, businesses, mut mine) = world().await;
    let other = sample_account("budi@warung.id", "Warung Budi");
    users.register(&other).await.unwrap();
    mine.update_profile(answered(Some(3)), mine.updated_at());

    businesses.update(&mine).await.unwrap();

    let theirs = businesses
        .find_by_owner(other.user.id())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(theirs.profile(), &WelcomeProfile::default());
    assert_eq!(theirs.name().as_str(), "Warung Budi");
}
