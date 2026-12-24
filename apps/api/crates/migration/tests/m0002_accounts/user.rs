use sea_orm_migration::sea_orm::SqlErr;

use crate::support::{FIRST_USER, SECOND_USER, count, insert_user, run, started};

#[tokio::test]
async fn stores_the_email_as_given_with_timestamps_filled_in() {
    let postgres = started().await;
    insert_user(&postgres, FIRST_USER, "Rani@KopiSenja.id")
        .await
        .expect("insert works");
    let stored = count(
        &postgres,
        "SELECT count(*) AS value FROM \"user\" WHERE email = 'Rani@KopiSenja.id' AND created_at IS NOT NULL AND updated_at IS NOT NULL",
    )
    .await;
    assert_eq!(stored, 1);
}

#[tokio::test]
async fn rejects_an_email_equal_ignoring_case() {
    let postgres = started().await;
    insert_user(&postgres, FIRST_USER, "Rani@KopiSenja.id")
        .await
        .expect("first insert works");
    let error = insert_user(&postgres, SECOND_USER, "rani@kopisenja.ID")
        .await
        .unwrap_err();
    assert!(
        matches!(error.sql_err(), Some(SqlErr::UniqueConstraintViolation(_))),
        "{error}"
    );
}

#[tokio::test]
async fn rejects_the_exact_same_email_and_accepts_a_different_one() {
    let postgres = started().await;
    insert_user(&postgres, FIRST_USER, "rani@kopisenja.id")
        .await
        .expect("first insert works");
    assert!(
        insert_user(&postgres, SECOND_USER, "rani@kopisenja.id")
            .await
            .is_err()
    );
    insert_user(&postgres, SECOND_USER, "rina@kopisenja.id")
        .await
        .expect("different email works");
}

#[tokio::test]
async fn rejects_an_email_longer_than_254_characters() {
    let postgres = started().await;
    let email = format!("{}@kopisenja.id", "a".repeat(250));
    assert!(insert_user(&postgres, FIRST_USER, &email).await.is_err());
}

#[tokio::test]
async fn rejects_a_duplicate_user_id() {
    let postgres = started().await;
    insert_user(&postgres, FIRST_USER, "rani@kopisenja.id")
        .await
        .expect("first insert works");
    assert!(
        insert_user(&postgres, FIRST_USER, "rina@kopisenja.id")
            .await
            .is_err()
    );
}

#[tokio::test]
async fn requires_a_name() {
    let postgres = started().await;
    let without_name = run(
        &postgres,
        &format!(
            "INSERT INTO \"user\" (id, email, password_hash) VALUES ('{FIRST_USER}', 'rani@kopisenja.id', 'hash')"
        ),
    )
    .await;
    assert!(without_name.is_err());
}

#[tokio::test]
async fn accepts_a_name_of_80_characters_and_rejects_81() {
    let postgres = started().await;
    let insert = |id: &str, email: &str, length: usize| {
        format!(
            "INSERT INTO \"user\" (id, name, email, password_hash) VALUES ('{id}', '{}', '{email}', 'hash')",
            "a".repeat(length)
        )
    };
    run(&postgres, &insert(FIRST_USER, "rani@kopisenja.id", 80))
        .await
        .expect("80 characters fit");
    assert!(
        run(&postgres, &insert(SECOND_USER, "rina@kopisenja.id", 81))
            .await
            .is_err()
    );
}
