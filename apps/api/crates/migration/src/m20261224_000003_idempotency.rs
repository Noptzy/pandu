use sea_orm_migration::prelude::*;

use crate::lock_timeout::set_lock_timeout;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[derive(DeriveIden)]
enum IdempotencyKey {
    Table,
    BusinessId,
    Key,
    RequestHash,
    Status,
    ContentType,
    Body,
    CreatedAt,
}

#[derive(DeriveIden)]
enum Business {
    Table,
    Id,
}

const REQUEST_HASH_LENGTH: u32 = 64;
const CONTENT_TYPE_LENGTH: u32 = 100;
const BUSINESS_FOREIGN_KEY: &str = "idempotency_key_business_id_fkey";
const CREATED_INDEX: &str = "idempotency_key_business_created_at_idx";

fn columns(table: &mut TableCreateStatement) -> &mut TableCreateStatement {
    table
        .col(ColumnDef::new(IdempotencyKey::BusinessId).uuid().not_null())
        .col(ColumnDef::new(IdempotencyKey::Key).uuid().not_null())
        .col(
            ColumnDef::new(IdempotencyKey::RequestHash)
                .string_len(REQUEST_HASH_LENGTH)
                .not_null(),
        )
        .col(ColumnDef::new(IdempotencyKey::Status).small_integer())
        .col(ColumnDef::new(IdempotencyKey::ContentType).string_len(CONTENT_TYPE_LENGTH))
        .col(ColumnDef::new(IdempotencyKey::Body).binary())
        .col(
            ColumnDef::new(IdempotencyKey::CreatedAt)
                .timestamp_with_time_zone()
                .not_null(),
        )
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        set_lock_timeout(manager).await?;
        let mut table = Table::create();
        columns(table.table(IdempotencyKey::Table))
            .primary_key(
                Index::create()
                    .col(IdempotencyKey::BusinessId)
                    .col(IdempotencyKey::Key),
            )
            .foreign_key(
                ForeignKey::create()
                    .name(BUSINESS_FOREIGN_KEY)
                    .from(IdempotencyKey::Table, IdempotencyKey::BusinessId)
                    .to(Business::Table, Business::Id)
                    .on_delete(ForeignKeyAction::Cascade),
            );
        manager.create_table(table).await?;
        manager
            .create_index(
                Index::create()
                    .name(CREATED_INDEX)
                    .table(IdempotencyKey::Table)
                    .col(IdempotencyKey::BusinessId)
                    .col(IdempotencyKey::CreatedAt)
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        set_lock_timeout(manager).await?;
        manager
            .drop_table(Table::drop().table(IdempotencyKey::Table).to_owned())
            .await
    }
}
