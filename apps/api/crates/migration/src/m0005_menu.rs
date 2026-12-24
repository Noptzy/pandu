use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[derive(DeriveIden)]
enum MenuItem {
    Table,
    Id,
    BusinessId,
    Name,
    Category,
    Price,
    Cost,
    Stock,
    ShelfLifeDays,
    Unit,
    CreatedAt,
    UpdatedAt,
}

#[derive(DeriveIden)]
enum Business {
    Table,
    Id,
}

const NAME_MAX_LENGTH: u32 = 80;
const CATEGORY_MAX_LENGTH: u32 = 16;
const UNIT_MAX_LENGTH: u32 = 8;

const BUSINESS_FOREIGN_KEY: &str = "menu_item_business_id_fkey";
const NAME_UNIQUE_INDEX: &str = "menu_item_business_name_key";
const OWNER_UNIQUE_INDEX: &str = "menu_item_business_id_id_key";

const CHECKS: [&str; 6] = [
    "price > 0",
    "cost > 0 AND cost <= price",
    "stock >= 0",
    "shelf_life_days >= 1",
    "category IN ('minuman', 'makanan', 'camilan', 'lainnya')",
    "unit IN ('porsi', 'gelas', 'pcs')",
];

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        create_table(manager).await?;
        create_indexes(manager).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(MenuItem::Table).to_owned())
            .await
    }
}

fn stamp(column: MenuItem) -> ColumnDef {
    ColumnDef::new(column)
        .timestamp_with_time_zone()
        .not_null()
        .default(Expr::current_timestamp())
        .take()
}

fn columns(table: &mut TableCreateStatement) -> &mut TableCreateStatement {
    table
        .col(ColumnDef::new(MenuItem::Id).uuid().not_null().primary_key())
        .col(ColumnDef::new(MenuItem::BusinessId).uuid().not_null())
        .col(
            ColumnDef::new(MenuItem::Name)
                .string_len(NAME_MAX_LENGTH)
                .not_null(),
        )
        .col(
            ColumnDef::new(MenuItem::Category)
                .string_len(CATEGORY_MAX_LENGTH)
                .not_null(),
        )
        .col(ColumnDef::new(MenuItem::Price).big_integer().not_null())
        .col(ColumnDef::new(MenuItem::Cost).big_integer().not_null())
        .col(ColumnDef::new(MenuItem::Stock).integer().not_null())
        .col(ColumnDef::new(MenuItem::ShelfLifeDays).integer().not_null())
        .col(
            ColumnDef::new(MenuItem::Unit)
                .string_len(UNIT_MAX_LENGTH)
                .not_null(),
        )
        .col(stamp(MenuItem::CreatedAt))
        .col(stamp(MenuItem::UpdatedAt))
}

async fn create_table(manager: &SchemaManager<'_>) -> Result<(), DbErr> {
    let mut table = Table::create();
    columns(table.table(MenuItem::Table));
    for check in CHECKS {
        table.check(Expr::cust(check));
    }
    table.foreign_key(
        ForeignKey::create()
            .name(BUSINESS_FOREIGN_KEY)
            .from(MenuItem::Table, MenuItem::BusinessId)
            .to(Business::Table, Business::Id)
            .on_delete(ForeignKeyAction::Cascade),
    );
    manager.create_table(table).await
}

async fn create_indexes(manager: &SchemaManager<'_>) -> Result<(), DbErr> {
    manager
        .get_connection()
        .execute_unprepared(&format!(
            "CREATE UNIQUE INDEX {NAME_UNIQUE_INDEX} ON menu_item (business_id, lower(name))"
        ))
        .await?;
    manager
        .create_index(
            Index::create()
                .unique()
                .name(OWNER_UNIQUE_INDEX)
                .table(MenuItem::Table)
                .col(MenuItem::BusinessId)
                .col(MenuItem::Id)
                .to_owned(),
        )
        .await
}
