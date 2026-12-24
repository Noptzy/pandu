use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[derive(DeriveIden)]
enum ProductionWeight {
    Table,
    BusinessId,
    Preset,
    Jual,
    Margin,
    Tumbuh,
    Putar,
    Biaya,
    Basi,
    UpdatedAt,
}

#[derive(DeriveIden)]
enum ProductionPlan {
    Table,
    Id,
    BusinessId,
    PlanDate,
    Lines,
    ApprovedAt,
}

#[derive(DeriveIden)]
enum Business {
    Table,
    Id,
}

const PRESET_MAX_LENGTH: u32 = 8;

const WEIGHT_FOREIGN_KEY: &str = "production_weight_business_id_fkey";
const PLAN_FOREIGN_KEY: &str = "production_plan_business_id_fkey";
const PLAN_INDEX: &str = "production_plan_business_approved_idx";

const WEIGHT_CHECKS: [&str; 3] = [
    "preset IN ('terlaris', 'untung', 'modal', 'custom')",
    "LEAST(jual, margin, tumbuh, putar, biaya, basi) >= 0",
    "jual + margin + tumbuh + putar + biaya + basi = 100",
];

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        create_weight(manager).await?;
        create_plan(manager).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(ProductionPlan::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(ProductionWeight::Table).to_owned())
            .await
    }
}

fn share(column: ProductionWeight) -> ColumnDef {
    ColumnDef::new(column).small_integer().not_null().take()
}

fn weight_columns(table: &mut TableCreateStatement) -> &mut TableCreateStatement {
    table
        .col(
            ColumnDef::new(ProductionWeight::BusinessId)
                .uuid()
                .not_null()
                .primary_key(),
        )
        .col(
            ColumnDef::new(ProductionWeight::Preset)
                .string_len(PRESET_MAX_LENGTH)
                .not_null(),
        )
        .col(share(ProductionWeight::Jual))
        .col(share(ProductionWeight::Margin))
        .col(share(ProductionWeight::Tumbuh))
        .col(share(ProductionWeight::Putar))
        .col(share(ProductionWeight::Biaya))
        .col(share(ProductionWeight::Basi))
        .col(
            ColumnDef::new(ProductionWeight::UpdatedAt)
                .timestamp_with_time_zone()
                .not_null()
                .default(Expr::current_timestamp()),
        )
}

async fn create_weight(manager: &SchemaManager<'_>) -> Result<(), DbErr> {
    let mut table = Table::create();
    weight_columns(table.table(ProductionWeight::Table));
    for check in WEIGHT_CHECKS {
        table.check(Expr::cust(check));
    }
    table.foreign_key(
        ForeignKey::create()
            .name(WEIGHT_FOREIGN_KEY)
            .from(ProductionWeight::Table, ProductionWeight::BusinessId)
            .to(Business::Table, Business::Id)
            .on_delete(ForeignKeyAction::Cascade),
    );
    manager.create_table(table).await
}

async fn create_plan(manager: &SchemaManager<'_>) -> Result<(), DbErr> {
    manager
        .create_table(
            Table::create()
                .table(ProductionPlan::Table)
                .col(
                    ColumnDef::new(ProductionPlan::Id)
                        .uuid()
                        .not_null()
                        .primary_key(),
                )
                .col(ColumnDef::new(ProductionPlan::BusinessId).uuid().not_null())
                .col(ColumnDef::new(ProductionPlan::PlanDate).date().not_null())
                .col(
                    ColumnDef::new(ProductionPlan::Lines)
                        .json_binary()
                        .not_null(),
                )
                .col(
                    ColumnDef::new(ProductionPlan::ApprovedAt)
                        .timestamp_with_time_zone()
                        .not_null(),
                )
                .check(Expr::cust("jsonb_typeof(lines) = 'array'"))
                .foreign_key(
                    ForeignKey::create()
                        .name(PLAN_FOREIGN_KEY)
                        .from(ProductionPlan::Table, ProductionPlan::BusinessId)
                        .to(Business::Table, Business::Id)
                        .on_delete(ForeignKeyAction::Cascade),
                )
                .to_owned(),
        )
        .await?;
    manager
        .create_index(
            Index::create()
                .name(PLAN_INDEX)
                .table(ProductionPlan::Table)
                .col(ProductionPlan::BusinessId)
                .col(ProductionPlan::ApprovedAt)
                .col(ProductionPlan::Id)
                .to_owned(),
        )
        .await
}
