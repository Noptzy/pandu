use pandu_migration::Migrator;
use sea_orm_migration::MigratorTrait;

use crate::support::{count, with_owner};

const NEW_TABLES: &str = "information_schema.tables WHERE table_schema = 'public' AND table_name IN ('session', 'email_outbox', 'idempotency_key', 'assistant_turn_approval')";
const POLICIES: &str = "pg_policies WHERE schemaname = 'public'";
const NEW_MIGRATIONS: u32 = 5;

#[tokio::test]
async fn the_five_steps_go_down_and_up_again_around_existing_data() {
    let postgres = with_owner().await;

    Migrator::down(&postgres.admin, Some(NEW_MIGRATIONS))
        .await
        .expect("down succeeds");
    let (tables, policies) = (
        count(&postgres, NEW_TABLES).await,
        count(&postgres, POLICIES).await,
    );
    let owners = count(&postgres, "business").await;
    Migrator::up(&postgres.admin, None)
        .await
        .expect("up succeeds again");

    assert_eq!((tables, policies, owners), (0, 0, 1));
    assert_eq!(count(&postgres, NEW_TABLES).await, 4);
    assert_eq!(count(&postgres, POLICIES).await, 8);
}
