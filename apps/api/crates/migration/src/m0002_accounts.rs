use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[derive(DeriveIden)]
enum User {
    Table,
    Id,
    Name,
    Email,
    PasswordHash,
    CreatedAt,
    UpdatedAt,
}

#[derive(DeriveIden)]
enum Business {
    Table,
    Id,
    OwnerId,
    Name,
    Stage,
    AreaId,
    FnbType,
    Customers,
    PriceRange,
    CreatedAt,
    UpdatedAt,
}

#[derive(DeriveIden)]
enum Area {
    Table,
    Id,
}

#[derive(DeriveIden)]
enum PasswordReset {
    Table,
    TokenHash,
    UserId,
    ExpiresAt,
    UsedAt,
    CreatedAt,
}

const PERSON_NAME_MAX_LENGTH: u32 = 80;
const EMAIL_MAX_LENGTH: u32 = 254;
const BUSINESS_NAME_MAX_LENGTH: u32 = 80;
const WELCOME_OPTION_MAX_LENGTH: u32 = 32;
const TOKEN_HASH_LENGTH: u32 = 64;

const EMAIL_UNIQUE_INDEX: &str = "user_email_lower_key";
const BUSINESS_OWNER_FOREIGN_KEY: &str = "business_owner_id_fkey";
const BUSINESS_AREA_FOREIGN_KEY: &str = "business_area_id_fkey";
const PASSWORD_RESET_USER_FOREIGN_KEY: &str = "password_reset_user_id_fkey";
const PASSWORD_RESET_USER_INDEX: &str = "password_reset_user_id_idx";

fn created_at_column(column: impl IntoIden) -> ColumnDef {
    ColumnDef::new(column)
        .timestamp_with_time_zone()
        .not_null()
        .default(Expr::current_timestamp())
        .take()
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        create_user(manager).await?;
        create_business(manager).await?;
        create_password_reset(manager).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(PasswordReset::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(Business::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(User::Table).to_owned())
            .await
    }
}

async fn create_user(manager: &SchemaManager<'_>) -> Result<(), DbErr> {
    manager
        .create_table(
            Table::create()
                .table(User::Table)
                .col(ColumnDef::new(User::Id).uuid().not_null().primary_key())
                .col(
                    ColumnDef::new(User::Name)
                        .string_len(PERSON_NAME_MAX_LENGTH)
                        .not_null(),
                )
                .col(
                    ColumnDef::new(User::Email)
                        .string_len(EMAIL_MAX_LENGTH)
                        .not_null(),
                )
                .col(ColumnDef::new(User::PasswordHash).text().not_null())
                .col(created_at_column(User::CreatedAt))
                .col(created_at_column(User::UpdatedAt))
                .to_owned(),
        )
        .await?;
    manager
        .get_connection()
        .execute_unprepared(&format!(
            "CREATE UNIQUE INDEX {EMAIL_UNIQUE_INDEX} ON \"user\" (lower(email))"
        ))
        .await?;
    Ok(())
}

async fn create_business(manager: &SchemaManager<'_>) -> Result<(), DbErr> {
    manager
        .create_table(
            Table::create()
                .table(Business::Table)
                .col(ColumnDef::new(Business::Id).uuid().not_null().primary_key())
                .col(
                    ColumnDef::new(Business::OwnerId)
                        .uuid()
                        .not_null()
                        .unique_key(),
                )
                .col(
                    ColumnDef::new(Business::Name)
                        .string_len(BUSINESS_NAME_MAX_LENGTH)
                        .not_null(),
                )
                .col(ColumnDef::new(Business::Stage).string_len(WELCOME_OPTION_MAX_LENGTH))
                .col(ColumnDef::new(Business::AreaId).small_integer())
                .col(ColumnDef::new(Business::FnbType).string_len(WELCOME_OPTION_MAX_LENGTH))
                .col(ColumnDef::new(Business::Customers).json_binary())
                .col(ColumnDef::new(Business::PriceRange).string_len(WELCOME_OPTION_MAX_LENGTH))
                .col(created_at_column(Business::CreatedAt))
                .col(created_at_column(Business::UpdatedAt))
                .check(Expr::cust("jsonb_typeof(customers) = 'array'"))
                .foreign_key(
                    ForeignKey::create()
                        .name(BUSINESS_OWNER_FOREIGN_KEY)
                        .from(Business::Table, Business::OwnerId)
                        .to(User::Table, User::Id)
                        .on_delete(ForeignKeyAction::Cascade),
                )
                .foreign_key(
                    ForeignKey::create()
                        .name(BUSINESS_AREA_FOREIGN_KEY)
                        .from(Business::Table, Business::AreaId)
                        .to(Area::Table, Area::Id),
                )
                .to_owned(),
        )
        .await
}

async fn create_password_reset(manager: &SchemaManager<'_>) -> Result<(), DbErr> {
    manager
        .create_table(
            Table::create()
                .table(PasswordReset::Table)
                .col(
                    ColumnDef::new(PasswordReset::TokenHash)
                        .string_len(TOKEN_HASH_LENGTH)
                        .not_null()
                        .primary_key(),
                )
                .col(ColumnDef::new(PasswordReset::UserId).uuid().not_null())
                .col(
                    ColumnDef::new(PasswordReset::ExpiresAt)
                        .timestamp_with_time_zone()
                        .not_null(),
                )
                .col(ColumnDef::new(PasswordReset::UsedAt).timestamp_with_time_zone())
                .col(created_at_column(PasswordReset::CreatedAt))
                .check(Expr::cust(format!(
                    "char_length(token_hash) = {TOKEN_HASH_LENGTH}"
                )))
                .foreign_key(
                    ForeignKey::create()
                        .name(PASSWORD_RESET_USER_FOREIGN_KEY)
                        .from(PasswordReset::Table, PasswordReset::UserId)
                        .to(User::Table, User::Id)
                        .on_delete(ForeignKeyAction::Cascade),
                )
                .to_owned(),
        )
        .await?;
    manager
        .create_index(
            Index::create()
                .name(PASSWORD_RESET_USER_INDEX)
                .table(PasswordReset::Table)
                .col(PasswordReset::UserId)
                .to_owned(),
        )
        .await
}
