use sea_orm_migration::prelude::*;

const SET_LOCK_TIMEOUT: &str = "SET LOCAL lock_timeout = '5s'";

pub async fn set_lock_timeout(manager: &SchemaManager<'_>) -> Result<(), DbErr> {
    manager
        .get_connection()
        .execute_unprepared(SET_LOCK_TIMEOUT)
        .await?;
    Ok(())
}
