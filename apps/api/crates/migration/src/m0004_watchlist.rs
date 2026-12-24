use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[derive(DeriveIden)]
enum WatchlistItem {
    Table,
    Id,
    BusinessId,
    AreaId,
    Profile,
    Note,
    SavedBy,
    SavedByUser,
    CreatedAt,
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

#[derive(DeriveIden)]
enum Area {
    Table,
    Id,
}

const PROFILE_MAX_LENGTH: u32 = 16;
const NOTE_MAX_LENGTH: u32 = 200;
const SAVED_BY_MAX_LENGTH: u32 = 16;

const BUSINESS_FOREIGN_KEY: &str = "watchlist_item_business_id_fkey";
const AREA_FOREIGN_KEY: &str = "watchlist_item_area_id_fkey";
const SAVED_BY_USER_FOREIGN_KEY: &str = "watchlist_item_saved_by_user_fkey";
const SPOT_UNIQUE_INDEX: &str = "watchlist_item_business_area_profile_key";
const CREATED_INDEX: &str = "watchlist_item_business_created_idx";
const SAVED_BY_USER_INDEX: &str = "watchlist_item_saved_by_user_idx";

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        create_table(manager).await?;
        create_indexes(manager).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(WatchlistItem::Table).to_owned())
            .await
    }
}

fn columns(table: &mut TableCreateStatement) -> &mut TableCreateStatement {
    table
        .col(
            ColumnDef::new(WatchlistItem::Id)
                .uuid()
                .not_null()
                .primary_key(),
        )
        .col(ColumnDef::new(WatchlistItem::BusinessId).uuid().not_null())
        .col(
            ColumnDef::new(WatchlistItem::AreaId)
                .small_integer()
                .not_null(),
        )
        .col(
            ColumnDef::new(WatchlistItem::Profile)
                .string_len(PROFILE_MAX_LENGTH)
                .not_null(),
        )
        .col(ColumnDef::new(WatchlistItem::Note).string_len(NOTE_MAX_LENGTH))
        .col(
            ColumnDef::new(WatchlistItem::SavedBy)
                .string_len(SAVED_BY_MAX_LENGTH)
                .not_null(),
        )
        .col(ColumnDef::new(WatchlistItem::SavedByUser).uuid().not_null())
        .col(
            ColumnDef::new(WatchlistItem::CreatedAt)
                .timestamp_with_time_zone()
                .not_null()
                .default(Expr::current_timestamp()),
        )
}

async fn create_table(manager: &SchemaManager<'_>) -> Result<(), DbErr> {
    let mut table = Table::create();
    columns(table.table(WatchlistItem::Table))
        .check(Expr::cust("profile IN ('coffee', 'eatery')"))
        .check(Expr::cust("saved_by IN ('owner', 'assistant')"))
        .foreign_key(
            ForeignKey::create()
                .name(BUSINESS_FOREIGN_KEY)
                .from(WatchlistItem::Table, WatchlistItem::BusinessId)
                .to(Business::Table, Business::Id)
                .on_delete(ForeignKeyAction::Cascade),
        )
        .foreign_key(
            ForeignKey::create()
                .name(SAVED_BY_USER_FOREIGN_KEY)
                .from(WatchlistItem::Table, WatchlistItem::SavedByUser)
                .to(User::Table, User::Id)
                .on_delete(ForeignKeyAction::Cascade),
        )
        .foreign_key(
            ForeignKey::create()
                .name(AREA_FOREIGN_KEY)
                .from(WatchlistItem::Table, WatchlistItem::AreaId)
                .to(Area::Table, Area::Id),
        );
    manager.create_table(table).await
}

async fn create_indexes(manager: &SchemaManager<'_>) -> Result<(), DbErr> {
    manager
        .create_index(
            Index::create()
                .unique()
                .name(SPOT_UNIQUE_INDEX)
                .table(WatchlistItem::Table)
                .col(WatchlistItem::BusinessId)
                .col(WatchlistItem::AreaId)
                .col(WatchlistItem::Profile)
                .to_owned(),
        )
        .await?;
    manager
        .create_index(
            Index::create()
                .name(CREATED_INDEX)
                .table(WatchlistItem::Table)
                .col(WatchlistItem::BusinessId)
                .col((WatchlistItem::CreatedAt, IndexOrder::Desc))
                .col(WatchlistItem::Id)
                .to_owned(),
        )
        .await?;
    manager
        .create_index(
            Index::create()
                .name(SAVED_BY_USER_INDEX)
                .table(WatchlistItem::Table)
                .col(WatchlistItem::SavedByUser)
                .to_owned(),
        )
        .await
}
