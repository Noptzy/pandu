use sea_orm_migration::prelude::*;

use crate::lock_timeout::set_lock_timeout;

#[derive(DeriveMigrationName)]
pub struct Migration;

const BUSINESS_TABLES: [&str; 8] = [
    "approval",
    "watchlist_item",
    "menu_item",
    "sale",
    "production_plan",
    "production_weight",
    "assistant_conversation",
    "idempotency_key",
];

const SAME_BUSINESS: &str =
    "business_id = nullif(current_setting('app.business_id', true), '')::uuid";

fn isolate(table: &str) -> String {
    format!(
        "ALTER TABLE {table} ENABLE ROW LEVEL SECURITY;
        ALTER TABLE {table} FORCE ROW LEVEL SECURITY;
        CREATE POLICY {table}_same_business ON {table} USING ({SAME_BUSINESS}) WITH CHECK ({SAME_BUSINESS});"
    )
}

fn open(table: &str) -> String {
    format!(
        "DROP POLICY {table}_same_business ON {table};
        ALTER TABLE {table} NO FORCE ROW LEVEL SECURITY;
        ALTER TABLE {table} DISABLE ROW LEVEL SECURITY;"
    )
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        set_lock_timeout(manager).await?;
        for table in BUSINESS_TABLES {
            manager
                .get_connection()
                .execute_unprepared(&isolate(table))
                .await?;
        }
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        set_lock_timeout(manager).await?;
        for table in BUSINESS_TABLES {
            manager
                .get_connection()
                .execute_unprepared(&open(table))
                .await?;
        }
        Ok(())
    }
}
