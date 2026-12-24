use sea_orm_migration::sea_orm::SqlErr;

use crate::support::{
    FIRST_BUSINESS, FIRST_USER, count, insert_area, insert_business, insert_user, run, started,
};

#[tokio::test]
async fn leaves_the_current_area_empty_by_default() {
    let postgres = started().await;
    insert_user(&postgres, FIRST_USER, "rani@kopisenja.id")
        .await
        .expect("user");
    insert_business(&postgres, FIRST_BUSINESS, FIRST_USER)
        .await
        .expect("business");
    let without_area = count(
        &postgres,
        "SELECT count(*) AS value FROM business WHERE area_id IS NULL",
    )
    .await;
    assert_eq!(without_area, 1);
}

#[tokio::test]
async fn accepts_a_business_in_an_existing_area() {
    let postgres = started().await;
    insert_user(&postgres, FIRST_USER, "rani@kopisenja.id")
        .await
        .expect("user");
    insert_area(&postgres, 29).await.expect("area");
    run(
        &postgres,
        &format!(
            "INSERT INTO business (id, owner_id, name, area_id) VALUES ('{FIRST_BUSINESS}', '{FIRST_USER}', 'Kopi Senja', 29)"
        ),
    )
    .await
    .expect("business in area 29");
    let in_area = count(
        &postgres,
        "SELECT count(*) AS value FROM business WHERE area_id = 29",
    )
    .await;
    assert_eq!(in_area, 1);
}

#[tokio::test]
async fn rejects_a_business_in_an_unknown_area() {
    let postgres = started().await;
    insert_user(&postgres, FIRST_USER, "rani@kopisenja.id")
        .await
        .expect("user");
    let error = run(
        &postgres,
        &format!(
            "INSERT INTO business (id, owner_id, name, area_id) VALUES ('{FIRST_BUSINESS}', '{FIRST_USER}', 'Kopi Senja', 7)"
        ),
    )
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
async fn refuses_to_delete_an_area_a_business_is_in() {
    let postgres = started().await;
    insert_user(&postgres, FIRST_USER, "rani@kopisenja.id")
        .await
        .expect("user");
    insert_area(&postgres, 7).await.expect("area");
    run(
        &postgres,
        &format!(
            "INSERT INTO business (id, owner_id, name, area_id) VALUES ('{FIRST_BUSINESS}', '{FIRST_USER}', 'Kopi Senja', 7)"
        ),
    )
    .await
    .expect("business in area 7");
    assert!(
        run(&postgres, "DELETE FROM area WHERE id = 7")
            .await
            .is_err()
    );
}
