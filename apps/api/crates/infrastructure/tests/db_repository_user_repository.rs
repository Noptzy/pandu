#![cfg(feature = "integration")]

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
async fn registers_the_user_and_the_business_and_reads_them_back() {
    let (postgres, repository) = repository().await;
    let account = sample_account("Rani@Kopi.ID", "Kopi Senja");

    repository.register(&account).await.unwrap();

    assert_eq!(counts(&postgres).await, (1, 1));
    let by_id = repository
        .find_by_id(account.user.id())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(by_id.user.email().as_str(), "Rani@Kopi.ID");
    assert_eq!(by_id.user.password_hash(), account.user.password_hash());
    assert_eq!(by_id.business.id(), account.business.id());
    assert_eq!(by_id.business.owner_id(), account.user.id());
    assert_eq!(by_id.business.name().as_str(), "Kopi Senja");
}

#[tokio::test]
async fn finds_by_email_ignoring_case_and_surrounding_spaces() {
    let (_postgres, repository) = repository().await;
    let account = sample_account("Rani@Kopi.ID", "Kopi Senja");
    repository.register(&account).await.unwrap();

    for text in ["rani@kopi.id", "RANI@KOPI.ID", "  Rani@Kopi.ID "] {
        let found = repository
            .find_by_email(&Email::parse(text).unwrap())
            .await
            .unwrap();

        assert_eq!(found.unwrap().user.id(), account.user.id(), "{text}");
    }
}

#[tokio::test]
async fn unknown_users_are_simply_not_found() {
    let (_postgres, repository) = repository().await;

    assert!(
        repository
            .find_by_id(Uuid::new_v4())
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        repository
            .find_by_email(&Email::parse("tidak@ada.id").unwrap())
            .await
            .unwrap()
            .is_none()
    );
}

#[tokio::test]
async fn an_email_that_differs_only_by_case_is_a_conflict_and_adds_nothing() {
    let (postgres, repository) = repository().await;
    repository
        .register(&sample_account("rani@kopi.id", "Kopi Senja"))
        .await
        .unwrap();

    for email in ["RANI@KOPI.ID", "Rani@Kopi.id"] {
        let result = repository
            .register(&sample_account(email, "Warung Budi"))
            .await;

        assert_eq!(result, Err(RegisterError::EmailTaken), "{email}");
    }
    assert_eq!(counts(&postgres).await, (1, 1));
}

#[tokio::test]
async fn removing_a_user_takes_the_business_with_it_and_leaves_others() {
    let (postgres, repository) = repository().await;
    let gone = sample_account("rani@kopi.id", "Kopi Senja");
    let kept = sample_account("budi@warung.id", "Warung Budi");
    repository.register(&gone).await.unwrap();
    repository.register(&kept).await.unwrap();

    repository.remove(gone.user.id()).await.unwrap();
    repository.remove(Uuid::new_v4()).await.unwrap();

    assert_eq!(counts(&postgres).await, (1, 1));
    assert!(
        repository
            .find_by_id(kept.user.id())
            .await
            .unwrap()
            .is_some()
    );
    repository
        .register(&sample_account("rani@kopi.id", "Kopi Senja"))
        .await
        .unwrap();
}
