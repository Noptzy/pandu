use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

const RETIRE_OLDER_TOKENS: &str = "
UPDATE password_reset AS older SET used_at = now()
WHERE older.used_at IS NULL AND EXISTS (
    SELECT 1 FROM password_reset AS newer
    WHERE newer.user_id = older.user_id
      AND newer.used_at IS NULL
      AND (newer.created_at, newer.token_hash) > (older.created_at, older.token_hash)
)";

const CREATE_INDEX: &str = "CREATE UNIQUE INDEX password_reset_pending_user_key ON password_reset (user_id) WHERE used_at IS NULL";

const DROP_INDEX: &str = "DROP INDEX password_reset_pending_user_key";

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let connection = manager.get_connection();
        connection.execute_unprepared(RETIRE_OLDER_TOKENS).await?;
        connection.execute_unprepared(CREATE_INDEX).await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(DROP_INDEX)
            .await?;
        Ok(())
    }
}
