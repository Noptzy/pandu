use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[derive(DeriveIden)]
enum Approval {
    Table,
    Id,
    BusinessId,
    Kind,
    Payload,
    Title,
    Description,
    Details,
    Status,
    RequestedAt,
    DecidedBy,
    DecidedAt,
    ExecutedAt,
}

#[derive(DeriveIden)]
enum Business {
    Table,
    Id,
}

#[derive(DeriveIden)]
enum User {
    Table,
    Id,
}

const KIND_MAX_LENGTH: u32 = 32;
const STATUS_MAX_LENGTH: u32 = 16;

const BUSINESS_FOREIGN_KEY: &str = "approval_business_id_fkey";
const DECIDED_BY_FOREIGN_KEY: &str = "approval_decided_by_fkey";
const REQUESTED_INDEX: &str = "approval_business_status_requested_idx";
const DECIDED_INDEX: &str = "approval_business_decided_idx";
const DECIDED_BY_INDEX: &str = "approval_decided_by_idx";

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        create_table(manager).await?;
        create_indexes(manager).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(Approval::Table).to_owned())
            .await
    }
}

fn columns(table: &mut TableCreateStatement) -> &mut TableCreateStatement {
    table
        .col(ColumnDef::new(Approval::Id).uuid().not_null().primary_key())
        .col(ColumnDef::new(Approval::BusinessId).uuid().not_null())
        .col(
            ColumnDef::new(Approval::Kind)
                .string_len(KIND_MAX_LENGTH)
                .not_null(),
        )
        .col(ColumnDef::new(Approval::Payload).json_binary().not_null())
        .col(ColumnDef::new(Approval::Title).text().not_null())
        .col(ColumnDef::new(Approval::Description).text().not_null())
        .col(ColumnDef::new(Approval::Details).json_binary().not_null())
        .col(
            ColumnDef::new(Approval::Status)
                .string_len(STATUS_MAX_LENGTH)
                .not_null(),
        )
        .col(
            ColumnDef::new(Approval::RequestedAt)
                .timestamp_with_time_zone()
                .not_null(),
        )
        .col(ColumnDef::new(Approval::DecidedBy).uuid())
        .col(ColumnDef::new(Approval::DecidedAt).timestamp_with_time_zone())
        .col(ColumnDef::new(Approval::ExecutedAt).timestamp_with_time_zone())
}

async fn create_table(manager: &SchemaManager<'_>) -> Result<(), DbErr> {
    let mut table = Table::create();
    columns(table.table(Approval::Table))
        .check(Expr::cust(
            "kind IN ('save_watchlist', 'save_production_plan', 'delete_duplicate_sales')",
        ))
        .check(Expr::cust("status IN ('pending', 'approved', 'rejected')"))
        .check(Expr::cust("jsonb_typeof(details) = 'array'"))
        .check(Expr::cust("(status = 'pending') = (decided_at IS NULL)"))
        .check(Expr::cust("(decided_at IS NULL) = (decided_by IS NULL)"))
        .check(Expr::cust("executed_at IS NULL OR status = 'approved'"))
        .foreign_key(
            ForeignKey::create()
                .name(BUSINESS_FOREIGN_KEY)
                .from(Approval::Table, Approval::BusinessId)
                .to(Business::Table, Business::Id)
                .on_delete(ForeignKeyAction::Cascade),
        )
        .foreign_key(
            ForeignKey::create()
                .name(DECIDED_BY_FOREIGN_KEY)
                .from(Approval::Table, Approval::DecidedBy)
                .to(User::Table, User::Id)
                .on_delete(ForeignKeyAction::Cascade),
        );
    manager.create_table(table).await
}

async fn create_indexes(manager: &SchemaManager<'_>) -> Result<(), DbErr> {
    manager
        .create_index(
            Index::create()
                .name(REQUESTED_INDEX)
                .table(Approval::Table)
                .col(Approval::BusinessId)
                .col(Approval::Status)
                .col((Approval::RequestedAt, IndexOrder::Desc))
                .col(Approval::Id)
                .to_owned(),
        )
        .await?;
    manager
        .create_index(
            Index::create()
                .name(DECIDED_INDEX)
                .table(Approval::Table)
                .col(Approval::BusinessId)
                .col((Approval::DecidedAt, IndexOrder::Desc))
                .col(Approval::Id)
                .to_owned(),
        )
        .await?;
    manager
        .create_index(
            Index::create()
                .name(DECIDED_BY_INDEX)
                .table(Approval::Table)
                .col(Approval::DecidedBy)
                .to_owned(),
        )
        .await
}
