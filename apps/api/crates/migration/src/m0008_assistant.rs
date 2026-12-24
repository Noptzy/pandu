use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[derive(DeriveIden)]
enum AssistantConversation {
    Table,
    Id,
    BusinessId,
    CreatedAt,
    UpdatedAt,
}

#[derive(DeriveIden)]
enum AssistantTurn {
    Table,
    Id,
    ConversationId,
    Question,
    Answer,
    Mode,
    CreatedAt,
}

#[derive(DeriveIden)]
enum AssistantStep {
    Table,
    TurnId,
    Position,
    Title,
    Status,
    Detail,
}

#[derive(DeriveIden)]
enum Business {
    Table,
    Id,
}

const CODE_MAX_LENGTH: u32 = 8;

const CONVERSATION_FOREIGN_KEY: &str = "assistant_conversation_business_id_fkey";
const TURN_FOREIGN_KEY: &str = "assistant_turn_conversation_id_fkey";
const STEP_FOREIGN_KEY: &str = "assistant_step_turn_id_fkey";
const CONVERSATION_INDEX: &str = "assistant_conversation_business_updated_idx";
const TURN_INDEX: &str = "assistant_turn_conversation_created_idx";

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        create_conversation(manager).await?;
        create_turn(manager).await?;
        create_step(manager).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(AssistantStep::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(AssistantTurn::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(AssistantConversation::Table).to_owned())
            .await
    }
}

fn moment(column: impl IntoIden) -> ColumnDef {
    ColumnDef::new(column)
        .timestamp_with_time_zone()
        .not_null()
        .take()
}

async fn create_conversation(manager: &SchemaManager<'_>) -> Result<(), DbErr> {
    manager
        .create_table(
            Table::create()
                .table(AssistantConversation::Table)
                .col(
                    ColumnDef::new(AssistantConversation::Id)
                        .uuid()
                        .not_null()
                        .primary_key(),
                )
                .col(
                    ColumnDef::new(AssistantConversation::BusinessId)
                        .uuid()
                        .not_null(),
                )
                .col(moment(AssistantConversation::CreatedAt))
                .col(moment(AssistantConversation::UpdatedAt))
                .foreign_key(
                    ForeignKey::create()
                        .name(CONVERSATION_FOREIGN_KEY)
                        .from(
                            AssistantConversation::Table,
                            AssistantConversation::BusinessId,
                        )
                        .to(Business::Table, Business::Id)
                        .on_delete(ForeignKeyAction::Cascade),
                )
                .to_owned(),
        )
        .await?;
    manager
        .create_index(
            Index::create()
                .name(CONVERSATION_INDEX)
                .table(AssistantConversation::Table)
                .col(AssistantConversation::BusinessId)
                .col(AssistantConversation::UpdatedAt)
                .col(AssistantConversation::Id)
                .to_owned(),
        )
        .await
}

async fn create_turn(manager: &SchemaManager<'_>) -> Result<(), DbErr> {
    manager
        .create_table(
            Table::create()
                .table(AssistantTurn::Table)
                .col(
                    ColumnDef::new(AssistantTurn::Id)
                        .uuid()
                        .not_null()
                        .primary_key(),
                )
                .col(
                    ColumnDef::new(AssistantTurn::ConversationId)
                        .uuid()
                        .not_null(),
                )
                .col(ColumnDef::new(AssistantTurn::Question).text().not_null())
                .col(ColumnDef::new(AssistantTurn::Answer).text().not_null())
                .col(
                    ColumnDef::new(AssistantTurn::Mode)
                        .string_len(CODE_MAX_LENGTH)
                        .not_null(),
                )
                .col(moment(AssistantTurn::CreatedAt))
                .check(Expr::cust("char_length(question) BETWEEN 1 AND 500"))
                .check(Expr::cust("mode IN ('model', 'local')"))
                .foreign_key(
                    ForeignKey::create()
                        .name(TURN_FOREIGN_KEY)
                        .from(AssistantTurn::Table, AssistantTurn::ConversationId)
                        .to(AssistantConversation::Table, AssistantConversation::Id)
                        .on_delete(ForeignKeyAction::Cascade),
                )
                .to_owned(),
        )
        .await?;
    manager
        .create_index(
            Index::create()
                .name(TURN_INDEX)
                .table(AssistantTurn::Table)
                .col(AssistantTurn::ConversationId)
                .col(AssistantTurn::CreatedAt)
                .col(AssistantTurn::Id)
                .to_owned(),
        )
        .await
}

async fn create_step(manager: &SchemaManager<'_>) -> Result<(), DbErr> {
    manager
        .create_table(
            Table::create()
                .table(AssistantStep::Table)
                .col(ColumnDef::new(AssistantStep::TurnId).uuid().not_null())
                .col(
                    ColumnDef::new(AssistantStep::Position)
                        .small_integer()
                        .not_null(),
                )
                .col(ColumnDef::new(AssistantStep::Title).text().not_null())
                .col(
                    ColumnDef::new(AssistantStep::Status)
                        .string_len(CODE_MAX_LENGTH)
                        .not_null(),
                )
                .col(ColumnDef::new(AssistantStep::Detail).text().not_null())
                .primary_key(
                    Index::create()
                        .col(AssistantStep::TurnId)
                        .col(AssistantStep::Position),
                )
                .check(Expr::cust("status IN ('done', 'failed')"))
                .foreign_key(
                    ForeignKey::create()
                        .name(STEP_FOREIGN_KEY)
                        .from(AssistantStep::Table, AssistantStep::TurnId)
                        .to(AssistantTurn::Table, AssistantTurn::Id)
                        .on_delete(ForeignKeyAction::Cascade),
                )
                .to_owned(),
        )
        .await
}
