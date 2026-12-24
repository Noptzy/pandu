#![cfg(feature = "integration")]

use chrono::{TimeDelta, Utc};
use pandu_domain::business::Business;
use pandu_domain::business::{BusinessRepository, BusinessWriteError};
use pandu_domain::user::{Account, PasswordResetRepository, UserRepository};
use pandu_infrastructure::db::entities::{business, password_reset, user};
use pandu_infrastructure::db::repository::{
    SeaOrmBusinessRepository, SeaOrmPasswordResetRepository, SeaOrmUserRepository,
};
use pandu_testkit::{FakeTokenGenerator, TestPostgres, sample_account, start_postgres};
use sea_orm::{EntityTrait, PaginatorTrait};
use uuid::Uuid;

struct World {
    postgres: TestPostgres,
    users: SeaOrmUserRepository,
    businesses: SeaOrmBusinessRepository,
    resets: SeaOrmPasswordResetRepository,
    mine: Account,
    theirs: Account,
}

async fn world() -> World {
    let postgres = start_postgres().await.unwrap();
    let users = SeaOrmUserRepository::new(postgres.connection.clone());
    let businesses = SeaOrmBusinessRepository::new(postgres.connection.clone());
    let resets = SeaOrmPasswordResetRepository::new(postgres.connection.clone());
    let mine = sample_account("rani@kopi.id", "Kopi Senja");
    let theirs = sample_account("budi@warung.id", "Warung Budi");
    users.register(&mine).await.unwrap();
    users.register(&theirs).await.unwrap();
    let now = Utc::now();
    for (number, account) in [(1, &mine), (2, &theirs)] {
        resets
            .issue(
                account.user.id(),
                &FakeTokenGenerator::reset(number),
                now,
                now + TimeDelta::minutes(30),
            )
            .await
            .unwrap();
    }
    World {
        postgres,
        users,
        businesses,
        resets,
        mine,
        theirs,
    }
}

async fn counts(postgres: &TestPostgres) -> (u64, u64, u64) {
    let connection = &postgres.connection;
    (
        user::Entity::find().count(connection).await.unwrap(),
        business::Entity::find().count(connection).await.unwrap(),
        password_reset::Entity::find()
            .count(connection)
            .await
            .unwrap(),
    )
}

#[tokio::test]
async fn deleting_removes_the_business_the_account_and_its_reset_rows_in_one_go() {
    let world = world().await;
    assert_eq!(counts(&world.postgres).await, (2, 2, 2));

    world
        .businesses
        .delete_with_account(&world.mine.business)
        .await
        .unwrap();

    assert_eq!(counts(&world.postgres).await, (1, 1, 1));
    assert!(
        world
            .users
            .find_by_id(world.mine.user.id())
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        world
            .users
            .find_by_email(world.mine.user.email())
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        world
            .businesses
            .find_by_owner(world.mine.user.id())
            .await
            .unwrap()
            .is_none()
    );
}

#[tokio::test]
async fn the_other_owners_data_is_left_completely_intact() {
    let world = world().await;

    world
        .businesses
        .delete_with_account(&world.mine.business)
        .await
        .unwrap();

    let theirs = world
        .users
        .find_by_id(world.theirs.user.id())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(theirs.business.name(), world.theirs.business.name());
    assert_eq!(theirs.user.email(), world.theirs.user.email());
    assert_eq!(
        world
            .resets
            .find_pending(&FakeTokenGenerator::reset(2), Utc::now())
            .await
            .unwrap(),
        Some(world.theirs.user.id())
    );
}

#[tokio::test]
async fn deleting_twice_reports_the_business_as_missing() {
    let world = world().await;
    world
        .businesses
        .delete_with_account(&world.mine.business)
        .await
        .unwrap();

    let again = world
        .businesses
        .delete_with_account(&world.mine.business)
        .await;

    assert_eq!(again, Err(BusinessWriteError::Missing));
    assert_eq!(counts(&world.postgres).await, (1, 1, 1));
}

#[tokio::test]
async fn a_business_paired_with_the_wrong_owner_deletes_nothing() {
    let world = world().await;
    let crossed = Business::restore(
        world.mine.business.id(),
        world.theirs.user.id(),
        world.mine.business.name().clone(),
        world.mine.business.profile().clone(),
        world.mine.business.created_at(),
        world.mine.business.updated_at(),
    );

    let outcome = world.businesses.delete_with_account(&crossed).await;

    assert_eq!(outcome, Err(BusinessWriteError::Missing));
    assert_eq!(counts(&world.postgres).await, (2, 2, 2));
}

#[tokio::test]
async fn an_unknown_business_deletes_nothing() {
    let world = world().await;
    let stranger = Business::restore(
        Uuid::new_v4(),
        Uuid::new_v4(),
        world.mine.business.name().clone(),
        world.mine.business.profile().clone(),
        world.mine.business.created_at(),
        world.mine.business.updated_at(),
    );

    let outcome = world.businesses.delete_with_account(&stranger).await;

    assert_eq!(outcome, Err(BusinessWriteError::Missing));
    assert_eq!(counts(&world.postgres).await, (2, 2, 2));
}

#[tokio::test]
async fn the_email_of_a_deleted_account_can_register_again() {
    let world = world().await;
    world
        .businesses
        .delete_with_account(&world.mine.business)
        .await
        .unwrap();

    let again = sample_account("rani@kopi.id", "Kopi Baru");

    assert!(world.users.register(&again).await.is_ok());
}
