use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[derive(DeriveIden)]
enum Sale {
    Table,
    Id,
    BusinessId,
    MenuItemId,
    SoldOn,
    Quantity,
    Revenue,
    CreatedAt,
}

#[derive(DeriveIden)]
enum Business {
    Table,
    Id,
}

#[derive(DeriveIden)]
enum MenuItem {
    Table,
    Id,
    BusinessId,
}

const BUSINESS_FOREIGN_KEY: &str = "sale_business_id_fkey";
const MENU_ITEM_FOREIGN_KEY: &str = "sale_menu_item_fkey";
const DATE_INDEX: &str = "sale_business_sold_on_idx";
const MENU_ITEM_INDEX: &str = "sale_business_menu_item_idx";

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        create_table(manager).await?;
        create_indexes(manager).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(Sale::Table).to_owned())
            .await
    }
}

fn columns(table: &mut TableCreateStatement) -> &mut TableCreateStatement {
    table
        .col(ColumnDef::new(Sale::Id).uuid().not_null().primary_key())
        .col(ColumnDef::new(Sale::BusinessId).uuid().not_null())
        .col(ColumnDef::new(Sale::MenuItemId).uuid().not_null())
        .col(ColumnDef::new(Sale::SoldOn).date().not_null())
        .col(ColumnDef::new(Sale::Quantity).integer().not_null())
        .col(ColumnDef::new(Sale::Revenue).big_integer().not_null())
        .col(
            ColumnDef::new(Sale::CreatedAt)
                .timestamp_with_time_zone()
                .not_null()
                .default(Expr::current_timestamp()),
        )
}

async fn create_table(manager: &SchemaManager<'_>) -> Result<(), DbErr> {
    let mut table = Table::create();
    columns(table.table(Sale::Table))
        .check(Expr::cust("quantity > 0"))
        .check(Expr::cust("revenue >= 0"))
        .foreign_key(
            ForeignKey::create()
                .name(BUSINESS_FOREIGN_KEY)
                .from(Sale::Table, Sale::BusinessId)
                .to(Business::Table, Business::Id)
                .on_delete(ForeignKeyAction::Cascade),
        )
        .foreign_key(
            ForeignKey::create()
                .name(MENU_ITEM_FOREIGN_KEY)
                .from(Sale::Table, (Sale::BusinessId, Sale::MenuItemId))
                .to(MenuItem::Table, (MenuItem::BusinessId, MenuItem::Id))
                .on_delete(ForeignKeyAction::Cascade),
        );
    manager.create_table(table).await
}

async fn create_indexes(manager: &SchemaManager<'_>) -> Result<(), DbErr> {
    manager
        .create_index(
            Index::create()
                .name(DATE_INDEX)
                .table(Sale::Table)
                .col(Sale::BusinessId)
                .col(Sale::SoldOn)
                .col(Sale::CreatedAt)
                .col(Sale::Id)
                .to_owned(),
        )
        .await?;
    manager
        .create_index(
            Index::create()
                .name(MENU_ITEM_INDEX)
                .table(Sale::Table)
                .col(Sale::BusinessId)
                .col(Sale::MenuItemId)
                .to_owned(),
        )
        .await
}
