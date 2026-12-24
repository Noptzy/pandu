#![cfg(feature = "integration")]

use pandu_domain::user::UserRepository;
use pandu_infrastructure::db::repository::SeaOrmUserRepository;
use pandu_infrastructure::db::repository::user_names::user_names;
use pandu_testkit::{sample_account, start_postgres};
use uuid::Uuid;

#[tokio::test]
async fn names_are_found_for_known_ids_only() {
    let postgres = start_postgres().await.unwrap();
    let account = sample_account("rani@kopi.id", "Kopi Senja");
    SeaOrmUserRepository::new(postgres.connection.clone())
        .register(&account)
        .await
        .unwrap();
    let id = account.user.id();

    let found = user_names(&postgres.connection, vec![id, id, Uuid::new_v4()])
        .await
        .unwrap();
    let none = user_names(&postgres.connection, Vec::new()).await.unwrap();

    assert_eq!(found.len(), 1);
    assert_eq!(found[&id], "Rani Lestari");
    assert!(none.is_empty());
}
