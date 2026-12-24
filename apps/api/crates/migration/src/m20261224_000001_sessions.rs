use sea_orm_migration::prelude::*;

use crate::lock_timeout::set_lock_timeout;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[derive(DeriveIden)]
enum Session {
    Table,
    TokenHash,
    UserId,
    IssuedAt,
    LastActiveAt,
}

#[derive(DeriveIden)]
enum User {
    Table,
    Id,
}

const TOKEN_HASH_LENGTH: u32 = 64;
const USER_FOREIGN_KEY: &str = "session_user_id_fkey";
const USER_INDEX: &str = "session_user_id_idx";

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        set_lock_timeout(manager).await?;
        manager
            .create_table(
                Table::create()
                    .table(Session::Table)
                    .col(
                        ColumnDef::new(Session::TokenHash)
                            .string_len(TOKEN_HASH_LENGTH)
                            .not_null()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(Session::UserId).uuid().not_null())
                    .col(
                        ColumnDef::new(Session::IssuedAt)
                            .timestamp_with_time_zone()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(Session::LastActiveAt)
                            .timestamp_with_time_zone()
                            .not_null(),
                    )
                    .check(Expr::cust("char_length(token_hash) = 64"))
                    .foreign_key(
                        ForeignKey::create()
                            .name(USER_FOREIGN_KEY)
                            .from(Session::Table, Session::UserId)
                            .to(User::Table, User::Id)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;
        manager
            .create_index(
                Index::create()
                    .name(USER_INDEX)
                    .table(Session::Table)
                    .col(Session::UserId)
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        set_lock_timeout(manager).await?;
        manager
            .drop_table(Table::drop().table(Session::Table).to_owned())
            .await
    }
}
