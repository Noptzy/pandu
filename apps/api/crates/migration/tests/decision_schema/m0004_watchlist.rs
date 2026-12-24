use pandu_migration::Migrator;
use pandu_testkit::TestPostgres;
use sea_orm_migration::MigratorTrait;

use crate::support::{
    FIRST_BUSINESS, FIRST_USER, SECOND_BUSINESS, SECOND_USER, count, insert_area, insert_business,
    insert_user, run, started, table_exists,
};

async fn two_owners() -> TestPostgres {
    let postgres = started().await;
    for (user, business, email) in [
        (FIRST_USER, FIRST_BUSINESS, "rani@kopi.id"),
        (SECOND_USER, SECOND_BUSINESS, "budi@warung.id"),
    ] {
        insert_user(&postgres, user, email).await.expect("user");
        insert_business(&postgres, business, user)
            .await
            .expect("business");
    }
    insert_area(&postgres, 3).await.expect("area");
    postgres
}

fn insert(business: &str, user: &str, area: i16, profile: &str, saved_by: &str) -> String {
    format!(
        "INSERT INTO watchlist_item (id, business_id, area_id, profile, saved_by, saved_by_user) VALUES (gen_random_uuid(), '{business}', {area}, '{profile}', '{saved_by}', '{user}')"
    )
}

#[tokio::test]
async fn one_area_is_saved_once_per_profile_and_business() {
    let postgres = two_owners().await;

    for sql in [
        insert(FIRST_BUSINESS, FIRST_USER, 3, "coffee", "owner"),
        insert(FIRST_BUSINESS, FIRST_USER, 3, "eatery", "assistant"),
        insert(SECOND_BUSINESS, SECOND_USER, 3, "coffee", "owner"),
    ] {
        run(&postgres, &sql).await.expect(&sql);
    }

    let again = insert(FIRST_BUSINESS, FIRST_USER, 3, "coffee", "assistant");
    assert!(run(&postgres, &again).await.is_err());
}

#[tokio::test]
async fn unknown_areas_profiles_and_savers_are_refused() {
    let postgres = two_owners().await;

    for sql in [
        insert(FIRST_BUSINESS, FIRST_USER, 99, "coffee", "owner"),
        insert(FIRST_BUSINESS, FIRST_USER, 3, "kopi", "owner"),
        insert(FIRST_BUSINESS, FIRST_USER, 3, "coffee", "system"),
    ] {
        assert!(run(&postgres, &sql).await.is_err(), "{sql}");
    }
}

#[tokio::test]
async fn migrates_up_down_and_up_again() {
    let postgres = started().await;
    assert!(table_exists(&postgres, "watchlist_item").await);

    Migrator::down(&postgres.admin, None)
        .await
        .expect("down succeeds");
    assert!(!table_exists(&postgres, "watchlist_item").await);

    Migrator::up(&postgres.admin, None)
        .await
        .expect("up succeeds again");
    assert!(table_exists(&postgres, "watchlist_item").await);
}

#[tokio::test]
async fn deleting_the_account_removes_its_items() {
    let postgres = started().await;
    insert_user(&postgres, FIRST_USER, "rani@kopi.id")
        .await
        .expect("user");
    insert_business(&postgres, FIRST_BUSINESS, FIRST_USER)
        .await
        .expect("business");
    insert_area(&postgres, 3).await.expect("area");
    run(
        &postgres,
        &format!(
            "INSERT INTO watchlist_item (id, business_id, area_id, profile, saved_by, saved_by_user) VALUES (gen_random_uuid(), '{FIRST_BUSINESS}', 3, 'coffee', 'owner', '{FIRST_USER}')"
        ),
    )
    .await
    .expect("item");

    run(
        &postgres,
        &format!("DELETE FROM \"user\" WHERE id = '{FIRST_USER}'"),
    )
    .await
    .expect("delete");

    assert_eq!(
        count(&postgres, "SELECT count(*) AS value FROM watchlist_item").await,
        0
    );
}
