#![cfg(feature = "integration")]

use pandu_domain::StorageError;
use pandu_domain::user::Email;
use pandu_domain::user::{RegisterError, UserRepository};
use pandu_infrastructure::db::entities::{business, user};
use pandu_infrastructure::db::repository::SeaOrmUserRepository;
use pandu_testkit::{TestPostgres, sample_account, start_postgres};
use sea_orm::{EntityTrait, PaginatorTrait};
use uuid::Uuid;

async fn repository() -> (TestPostgres, SeaOrmUserRepository) {
    let postgres = start_postgres().await.unwrap();
    let repository = SeaOrmUserRepository::new(postgres.connection.clone());
    (postgres, repository)
}

async fn counts(postgres: &TestPostgres) -> (u64, u64) {
    (
        user::Entity::find()
            .count(&postgres.connection)
            .await
            .unwrap(),
        business::Entity::find()
            .count(&postgres.connection)
            .await
            .unwrap(),
    )
}

#[tokio::test]
async fn twenty_simultaneous_registrations_of_one_email_create_exactly_one_account() {
    let (postgres, repository) = repository().await;
    let mut tasks = Vec::new();
    for index in 0..20 {
        let repository = repository.clone();
        let email = if index % 2 == 0 {
            "rani@kopi.id"
        } else {
            "RANI@kopi.id"
        };
        tasks.push(tokio::spawn(async move {
            repository
                .register(&sample_account(email, "Kopi Senja"))
                .await
        }));
    }

    let mut created = 0;
    for task in tasks {
        match task.await.unwrap() {
            Ok(()) => created += 1,
            Err(error) => assert_eq!(error, RegisterError::EmailTaken),
        }
    }

    assert_eq!(created, 1);
    assert_eq!(counts(&postgres).await, (1, 1));
}

#[tokio::test]
async fn a_failure_while_saving_the_business_leaves_no_user_behind() {
    let (postgres, repository) = repository().await;
    let first = sample_account("rani@kopi.id", "Kopi Senja");
    repository.register(&first).await.unwrap();
    let mut second = sample_account("budi@warung.id", "Warung Budi");
    second.business = pandu_domain::business::Business::create(
        first.business.id(),
        second.user.id(),
        second.business.name().clone(),
        second.business.created_at(),
    );

    let result = repository.register(&second).await;

    assert!(matches!(result, Err(RegisterError::Storage(_))));
    assert_eq!(counts(&postgres).await, (1, 1));
    assert!(
        repository
            .find_by_email(second.user.email())
            .await
            .unwrap()
            .is_none()
    );
}

#[tokio::test]
async fn names_with_unicode_emoji_and_maximum_length_are_kept_exactly() {
    let (_postgres, repository) = repository().await;
    let mut account = sample_account("rani@kopi.id", "Kedai Kopi ☕ Ñandú");
    account.user = pandu_domain::user::User::restore(
        account.user.id(),
        pandu_domain::user::PersonName::parse(&format!("Wulan 🌙 {}", "é".repeat(70))).unwrap(),
        Email::parse(&format!("{}@kopi.id", "a".repeat(60))).unwrap(),
        account.user.password_hash().clone(),
        account.user.created_at(),
        account.user.updated_at(),
    );

    repository.register(&account).await.unwrap();

    let stored = repository
        .find_by_id(account.user.id())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(stored.user.name(), account.user.name());
    assert_eq!(stored.user.email().as_str(), account.user.email().as_str());
    assert_eq!(stored.business.name().as_str(), "Kedai Kopi ☕ Ñandú");
}

#[tokio::test]
async fn a_database_that_is_gone_is_unavailable_not_a_panic() {
    let (postgres, repository) = repository().await;
    postgres.connection.clone().close().await.unwrap();

    let result = repository.find_by_id(Uuid::new_v4()).await;

    assert_eq!(result, Err(StorageError::Unavailable));
    assert!(matches!(
        repository
            .register(&sample_account("rani@kopi.id", "Kopi Senja"))
            .await,
        Err(RegisterError::Storage(StorageError::Unavailable))
    ));
}
