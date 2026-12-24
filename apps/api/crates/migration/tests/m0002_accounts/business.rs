use sea_orm_migration::sea_orm::SqlErr;

use crate::support::{
    FIRST_BUSINESS, FIRST_USER, SECOND_BUSINESS, SECOND_USER, count, insert_business, insert_user,
    run, started,
};

#[tokio::test]
async fn allows_only_one_business_per_user() {
    let postgres = started().await;
    insert_user(&postgres, FIRST_USER, "rani@kopisenja.id")
        .await
        .expect("user");
    insert_business(&postgres, FIRST_BUSINESS, FIRST_USER)
        .await
        .expect("first business");
    let error = insert_business(&postgres, SECOND_BUSINESS, FIRST_USER)
        .await
        .unwrap_err();
    assert!(
        matches!(error.sql_err(), Some(SqlErr::UniqueConstraintViolation(_))),
        "{error}"
    );
}

#[tokio::test]
async fn rejects_a_business_for_an_unknown_owner() {
    let postgres = started().await;
    let error = insert_business(&postgres, FIRST_BUSINESS, FIRST_USER)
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
async fn leaves_the_welcome_answers_empty_until_filled() {
    let postgres = started().await;
    insert_user(&postgres, FIRST_USER, "rani@kopisenja.id")
        .await
        .expect("user");
    insert_business(&postgres, FIRST_BUSINESS, FIRST_USER)
        .await
        .expect("business");
    let unanswered = count(
        &postgres,
        "SELECT count(*) AS value FROM business WHERE stage IS NULL AND fnb_type IS NULL AND customers IS NULL AND price_range IS NULL",
    )
    .await;
    assert_eq!(unanswered, 1);
}

#[tokio::test]
async fn accepts_a_filled_welcome_profile() {
    let postgres = started().await;
    insert_user(&postgres, FIRST_USER, "rani@kopisenja.id")
        .await
        .expect("user");
    run(
        &postgres,
        &format!(
            "INSERT INTO business (id, owner_id, name, stage, fnb_type, customers, price_range) VALUES ('{FIRST_BUSINESS}', '{FIRST_USER}', 'Kopi Senja', 'jalan', 'kopi', '[\"mahasiswa\", \"keluarga\"]', 'menengah')"
        ),
    )
    .await
    .expect("filled profile is stored");
    let customers = count(
        &postgres,
        "SELECT jsonb_array_length(customers)::bigint AS value FROM business",
    )
    .await;
    assert_eq!(customers, 2);
}

#[tokio::test]
async fn accepts_an_empty_customer_list_and_rejects_a_non_array() {
    let postgres = started().await;
    insert_user(&postgres, FIRST_USER, "rani@kopisenja.id")
        .await
        .expect("user");
    insert_user(&postgres, SECOND_USER, "rina@kopisenja.id")
        .await
        .expect("second user");
    run(
        &postgres,
        &format!(
            "INSERT INTO business (id, owner_id, name, customers) VALUES ('{FIRST_BUSINESS}', '{FIRST_USER}', 'Kopi Senja', '[]')"
        ),
    )
    .await
    .expect("empty list is stored");
    let rejected = run(
        &postgres,
        &format!(
            "INSERT INTO business (id, owner_id, name, customers) VALUES ('{SECOND_BUSINESS}', '{SECOND_USER}', 'Kopi Fajar', '\"mahasiswa\"')"
        ),
    )
    .await;
    assert!(rejected.is_err());
}

#[tokio::test]
async fn accepts_a_name_of_80_characters_and_rejects_81() {
    let postgres = started().await;
    insert_user(&postgres, FIRST_USER, "rani@kopisenja.id")
        .await
        .expect("user");
    insert_user(&postgres, SECOND_USER, "rina@kopisenja.id")
        .await
        .expect("second user");
    let insert = |id: &str, owner: &str, length: usize| {
        format!(
            "INSERT INTO business (id, owner_id, name) VALUES ('{id}', '{owner}', '{}')",
            "a".repeat(length)
        )
    };
    run(&postgres, &insert(FIRST_BUSINESS, FIRST_USER, 80))
        .await
        .expect("80 characters fit");
    assert!(
        run(&postgres, &insert(SECOND_BUSINESS, SECOND_USER, 81))
            .await
            .is_err()
    );
}
