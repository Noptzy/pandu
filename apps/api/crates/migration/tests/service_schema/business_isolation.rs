use pandu_testkit::TestPostgres;
use sea_orm_migration::sea_orm::{ConnectionTrait, DbErr, TransactionTrait};

use crate::support::{BUSINESS, count, run, with_owner};

async fn write_as(postgres: &TestPostgres, business: Option<&str>, sql: &str) -> Result<(), DbErr> {
    let transaction = postgres.connection.begin().await?;
    if let Some(business) = business {
        let entering = format!("SET LOCAL app.business_id = '{business}'");
        transaction.execute_unprepared(&entering).await?;
    }
    transaction.execute_unprepared(sql).await?;
    transaction.commit().await
}

#[tokio::test]
async fn every_table_with_a_business_is_isolated_even_from_its_owner() {
    let postgres = with_owner().await;

    let scoped =
        "information_schema.columns WHERE table_schema = 'public' AND column_name = 'business_id'";
    let isolated = "pg_class JOIN pg_policies ON tablename = relname WHERE relrowsecurity AND relforcerowsecurity AND policyname = relname || '_same_business'";

    assert_eq!(count(&postgres, scoped).await, 8);
    assert_eq!(count(&postgres, isolated).await, 8);
}

#[tokio::test]
async fn the_application_role_needs_the_right_business_to_write() {
    let postgres = with_owner().await;
    let weights = format!(
        "INSERT INTO production_weight (business_id, preset, jual, margin, tumbuh, putar, biaya, basi) VALUES ('{BUSINESS}', 'modal', 15, 15, 10, 25, 15, 20)"
    );

    for business in [None, Some(""), Some("00000000-0000-0000-0000-0000000000a2")] {
        let refused = write_as(&postgres, business, &weights).await;
        assert!(refused.is_err(), "{business:?}");
    }
    write_as(&postgres, Some(BUSINESS), &weights)
        .await
        .expect("the right business may write");
    assert_eq!(count(&postgres, "production_weight").await, 1);
}

#[tokio::test]
async fn deleting_a_business_still_cascades_through_isolated_tables() {
    let postgres = with_owner().await;
    run(
        &postgres,
        &format!(
            "INSERT INTO production_weight (business_id, preset, jual, margin, tumbuh, putar, biaya, basi) VALUES ('{BUSINESS}', 'modal', 15, 15, 10, 25, 15, 20)"
        ),
    )
    .await
    .unwrap();

    postgres
        .connection
        .execute_unprepared("DELETE FROM business")
        .await
        .expect("the application may delete a business");

    assert_eq!(count(&postgres, "production_weight").await, 0);
}
