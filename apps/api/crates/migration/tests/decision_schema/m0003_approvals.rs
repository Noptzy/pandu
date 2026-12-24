use pandu_migration::Migrator;
use pandu_testkit::TestPostgres;
use sea_orm_migration::MigratorTrait;

use crate::support::{
    FIRST_BUSINESS, FIRST_USER, SECOND_BUSINESS, count, insert_business, insert_user, run, started,
    table_exists,
};

async fn owned() -> TestPostgres {
    let postgres = started().await;
    insert_user(&postgres, FIRST_USER, "rani@kopi.id")
        .await
        .expect("user");
    insert_business(&postgres, FIRST_BUSINESS, FIRST_USER)
        .await
        .expect("business");
    postgres
}

fn insert(business: &str, kind: &str, status: &str, extra: (&str, &str, &str)) -> String {
    let (decided_by, decided_at, executed_at) = extra;
    format!(
        "INSERT INTO approval (id, business_id, kind, payload, title, description, details, status, requested_at, decided_by, decided_at, executed_at) VALUES (gen_random_uuid(), '{business}', '{kind}', '{{}}', 't', 'd', '[]', '{status}', now(), {decided_by}, {decided_at}, {executed_at})"
    )
}

const OPEN: (&str, &str, &str) = ("NULL", "NULL", "NULL");

#[tokio::test]
async fn a_pending_row_and_a_decided_row_are_accepted() {
    let postgres = owned().await;
    let user = format!("'{FIRST_USER}'");

    for sql in [
        insert(FIRST_BUSINESS, "save_watchlist", "pending", OPEN),
        insert(
            FIRST_BUSINESS,
            "delete_duplicate_sales",
            "approved",
            (&user, "now()", "now()"),
        ),
        insert(
            FIRST_BUSINESS,
            "save_production_plan",
            "rejected",
            (&user, "now()", "NULL"),
        ),
    ] {
        run(&postgres, &sql).await.expect(&sql);
    }
}

#[tokio::test]
async fn states_that_make_no_sense_are_refused() {
    let postgres = owned().await;
    let user = format!("'{FIRST_USER}'");

    for sql in [
        insert(FIRST_BUSINESS, "delete_everything", "pending", OPEN),
        insert(FIRST_BUSINESS, "save_watchlist", "done", OPEN),
        insert(FIRST_BUSINESS, "save_watchlist", "approved", OPEN),
        insert(
            FIRST_BUSINESS,
            "save_watchlist",
            "pending",
            (&user, "now()", "NULL"),
        ),
        insert(
            FIRST_BUSINESS,
            "save_watchlist",
            "rejected",
            (&user, "now()", "now()"),
        ),
        insert(
            FIRST_BUSINESS,
            "save_watchlist",
            "approved",
            ("NULL", "now()", "NULL"),
        ),
    ] {
        assert!(run(&postgres, &sql).await.is_err(), "{sql}");
    }
}

#[tokio::test]
async fn an_approval_needs_an_existing_business() {
    let postgres = owned().await;
    let sql = insert(SECOND_BUSINESS, "save_watchlist", "pending", OPEN);

    assert!(run(&postgres, &sql).await.is_err());
}

#[tokio::test]
async fn migrates_up_down_and_up_again() {
    let postgres = started().await;
    assert!(table_exists(&postgres, "approval").await);

    Migrator::down(&postgres.admin, None)
        .await
        .expect("down succeeds");
    assert!(!table_exists(&postgres, "approval").await);

    Migrator::up(&postgres.admin, None)
        .await
        .expect("up succeeds again");
    assert!(table_exists(&postgres, "approval").await);
}

#[tokio::test]
async fn deleting_the_business_removes_its_approvals() {
    let postgres = started().await;
    insert_user(&postgres, FIRST_USER, "rani@kopi.id")
        .await
        .expect("user");
    insert_business(&postgres, FIRST_BUSINESS, FIRST_USER)
        .await
        .expect("business");
    run(
        &postgres,
        &format!(
            "INSERT INTO approval (id, business_id, kind, payload, title, description, details, status, requested_at) VALUES (gen_random_uuid(), '{FIRST_BUSINESS}', 'save_watchlist', '{{}}', 't', 'd', '[]', 'pending', now())"
        ),
    )
    .await
    .expect("approval");

    run(
        &postgres,
        &format!("DELETE FROM business WHERE id = '{FIRST_BUSINESS}'"),
    )
    .await
    .expect("delete");

    assert_eq!(
        count(&postgres, "SELECT count(*) AS value FROM approval").await,
        0
    );
}
