use sea_orm_migration::prelude::*;

use crate::lock_timeout::set_lock_timeout;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[derive(DeriveIden)]
enum AssistantTurn {
    Table,
    Id,
    Map,
    Production,
}

#[derive(DeriveIden)]
enum AssistantTurnApproval {
    Table,
    TurnId,
    ApprovalId,
}

#[derive(DeriveIden)]
enum Approval {
    Table,
    Id,
}

const TURN_FOREIGN_KEY: &str = "assistant_turn_approval_turn_id_fkey";
const APPROVAL_FOREIGN_KEY: &str = "assistant_turn_approval_approval_id_fkey";
const APPROVAL_INDEX: &str = "assistant_turn_approval_approval_idx";

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        set_lock_timeout(manager).await?;
        manager
            .alter_table(
                Table::alter()
                    .table(AssistantTurn::Table)
                    .add_column(ColumnDef::new(AssistantTurn::Map).json_binary())
                    .add_column(ColumnDef::new(AssistantTurn::Production).json_binary())
                    .to_owned(),
            )
            .await?;
        create_turn_approval(manager).await?;
        manager
            .create_index(
                Index::create()
                    .name(APPROVAL_INDEX)
                    .table(AssistantTurnApproval::Table)
                    .col(AssistantTurnApproval::ApprovalId)
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        set_lock_timeout(manager).await?;
        manager
            .drop_table(Table::drop().table(AssistantTurnApproval::Table).to_owned())
            .await?;
        manager
            .alter_table(
                Table::alter()
                    .table(AssistantTurn::Table)
                    .drop_column(AssistantTurn::Map)
                    .drop_column(AssistantTurn::Production)
                    .to_owned(),
            )
            .await
    }
}

async fn create_turn_approval(manager: &SchemaManager<'_>) -> Result<(), DbErr> {
    manager
        .create_table(
            Table::create()
                .table(AssistantTurnApproval::Table)
                .col(
                    ColumnDef::new(AssistantTurnApproval::TurnId)
                        .uuid()
                        .not_null(),
                )
                .col(
                    ColumnDef::new(AssistantTurnApproval::ApprovalId)
                        .uuid()
                        .not_null(),
                )
                .primary_key(
                    Index::create()
                        .col(AssistantTurnApproval::TurnId)
                        .col(AssistantTurnApproval::ApprovalId),
                )
                .foreign_key(
                    ForeignKey::create()
                        .name(TURN_FOREIGN_KEY)
                        .from(AssistantTurnApproval::Table, AssistantTurnApproval::TurnId)
                        .to(AssistantTurn::Table, AssistantTurn::Id)
                        .on_delete(ForeignKeyAction::Cascade),
                )
                .foreign_key(
                    ForeignKey::create()
                        .name(APPROVAL_FOREIGN_KEY)
                        .from(
                            AssistantTurnApproval::Table,
                            AssistantTurnApproval::ApprovalId,
                        )
                        .to(Approval::Table, Approval::Id)
                        .on_delete(ForeignKeyAction::Cascade),
                )
                .to_owned(),
        )
        .await
}
