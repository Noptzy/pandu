use pandu_migration::Migrator;
use sea_orm_migration::MigratorTrait;

use crate::support::{FIRST_USER, SECOND_USER, count, insert_user, started, table_exists};

const ACCOUNT_TABLES: [&str; 3] = ["user", "business", "password_reset"];

#[tokio::test]
async fn creates_the_three_account_tables() {
    let postgres = started().await;
    for table in ACCOUNT_TABLES {
        assert!(table_exists(&postgres, table).await, "{table}");
    }
}

#[tokio::test]
async fn migrates_down_then_up_again() {
    let postgres = started().await;
    Migrator::down(&postgres.admin, None)
        .await
        .expect("down succeeds");
    for table in ACCOUNT_TABLES {
        assert!(
            !table_exists(&postgres, table).await,
            "{table} should be gone"
        );
    }
    Migrator::up(&postgres.admin, None)
        .await
        .expect("up succeeds again");
    for table in ACCOUNT_TABLES {
        assert!(
            table_exists(&postgres, table).await,
            "{table} should be back"
        );
    }
    insert_user(&postgres, FIRST_USER, "Rani@KopiSenja.id")
        .await
        .expect("insert after the second up");
    assert!(
        insert_user(&postgres, SECOND_USER, "rani@kopisenja.id")
            .await
            .is_err()
    );
}

#[tokio::test]
async fn running_up_twice_changes_nothing() {
    let postgres = started().await;
    insert_user(&postgres, FIRST_USER, "rani@kopisenja.id")
        .await
        .expect("user");
    Migrator::up(&postgres.admin, None)
        .await
        .expect("second up is a no-op");
    assert_eq!(
        count(&postgres, "SELECT count(*) AS value FROM \"user\"").await,
        1
    );
}
