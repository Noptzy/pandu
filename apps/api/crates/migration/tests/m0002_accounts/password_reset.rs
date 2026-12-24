use pandu_testkit::TestPostgres;
use sea_orm_migration::sea_orm::{DbErr, SqlErr};

use crate::support::{
    FIRST_BUSINESS, FIRST_USER, count, insert_business, insert_user, run, started,
};

const TOKEN_HASH: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
const OTHER_TOKEN_HASH: &str = "fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210";

async fn insert_reset(postgres: &TestPostgres, token_hash: &str, user: &str) -> Result<(), DbErr> {
    let sql = format!(
        "INSERT INTO password_reset (token_hash, user_id, expires_at) VALUES ('{token_hash}', '{user}', now() + interval '30 minutes')"
    );
    run(postgres, &sql).await
}

#[tokio::test]
async fn stores_a_token_that_is_unused_and_unique() {
    let postgres = started().await;
    insert_user(&postgres, FIRST_USER, "rani@kopisenja.id")
        .await
        .expect("user");
    insert_reset(&postgres, TOKEN_HASH, FIRST_USER)
        .await
        .expect("first token");
    let unused = count(
        &postgres,
        "SELECT count(*) AS value FROM password_reset WHERE used_at IS NULL AND created_at IS NOT NULL",
    )
    .await;
    assert_eq!(unused, 1);
    assert!(
        insert_reset(&postgres, TOKEN_HASH, FIRST_USER)
            .await
            .is_err()
    );
    assert!(
        insert_reset(&postgres, OTHER_TOKEN_HASH, FIRST_USER)
            .await
            .is_err()
    );
    run(&postgres, "UPDATE password_reset SET used_at = now()")
        .await
        .expect("token is retired");
    insert_reset(&postgres, OTHER_TOKEN_HASH, FIRST_USER)
        .await
        .expect("a spent token frees the slot");
}

#[tokio::test]
async fn rejects_a_token_for_an_unknown_user() {
    let postgres = started().await;
    let error = insert_reset(&postgres, TOKEN_HASH, FIRST_USER)
        .await
        .unwrap_err();
    assert!(
        matches!(
            error.sql_err(),
            Some(SqlErr::ForeignKeyConstraintViolation(_))
        ),
        "{error}"
    );
}

#[tokio::test]
async fn rejects_a_token_hash_that_is_not_64_characters() {
    let postgres = started().await;
    insert_user(&postgres, FIRST_USER, "rani@kopisenja.id")
        .await
        .expect("user");
    assert!(insert_reset(&postgres, "short", FIRST_USER).await.is_err());
}

#[tokio::test]
async fn indexes_tokens_by_user() {
    let postgres = started().await;
    let indexed = count(
        &postgres,
        "SELECT count(*) AS value FROM pg_indexes WHERE tablename = 'password_reset' AND indexname = 'password_reset_user_id_idx'",
    )
    .await;
    assert_eq!(indexed, 1);
}

#[tokio::test]
async fn deleting_a_user_removes_the_business_and_tokens() {
    let postgres = started().await;
    insert_user(&postgres, FIRST_USER, "rani@kopisenja.id")
        .await
        .expect("user");
    insert_business(&postgres, FIRST_BUSINESS, FIRST_USER)
        .await
        .expect("business");
    insert_reset(&postgres, TOKEN_HASH, FIRST_USER)
        .await
        .expect("token");
    run(
        &postgres,
        &format!("DELETE FROM \"user\" WHERE id = '{FIRST_USER}'"),
    )
    .await
    .expect("delete works");
    assert_eq!(
        count(&postgres, "SELECT count(*) AS value FROM business").await,
        0
    );
    assert_eq!(
        count(&postgres, "SELECT count(*) AS value FROM password_reset").await,
        0
    );
}
