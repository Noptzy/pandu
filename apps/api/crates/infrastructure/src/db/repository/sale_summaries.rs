use pandu_domain::sales::SaleRange;
use sea_orm::sea_query::{Alias, Asterisk, Expr, Func, Query};
use sea_orm::{
    ColumnTrait, ConnectionTrait, DbErr, EntityTrait, QueryFilter, QuerySelect, QueryTrait, Select,
    StatementBuilder,
};
use uuid::Uuid;

use crate::db::entities::sale::{Column, Entity};

const TOTAL: &str = "total";

#[must_use]
pub fn sold_between(business_id: Uuid, range: SaleRange) -> Select<Entity> {
    Entity::find()
        .filter(Column::BusinessId.eq(business_id))
        .filter(Column::SoldOn.between(range.from, range.to))
}

#[must_use]
pub fn daily_totals(business_id: Uuid, range: SaleRange) -> Select<Entity> {
    sold_between(business_id, range)
        .select_only()
        .column(Column::MenuItemId)
        .column(Column::SoldOn)
        .column_as(
            Expr::expr(Column::Quantity.sum()).cast_as(Alias::new("bigint")),
            "units",
        )
        .column_as(Column::Id.count(), "entries")
        .group_by(Column::MenuItemId)
        .group_by(Column::SoldOn)
}

#[must_use]
pub fn totals_by_menu_item(business_id: Uuid) -> Select<Entity> {
    Entity::find()
        .select_only()
        .column(Column::MenuItemId)
        .column_as(Column::Id.count(), "entries")
        .filter(Column::BusinessId.eq(business_id))
        .group_by(Column::MenuItemId)
}

pub async fn bounded_total<C: ConnectionTrait>(
    db: &C,
    rows: Select<Entity>,
    cap: u64,
) -> Result<u64, DbErr> {
    let bounded = rows
        .select_only()
        .column(Column::Id)
        .limit(cap)
        .into_query();
    let query = Query::select()
        .expr_as(Func::count(Expr::col(Asterisk)), Alias::new(TOTAL))
        .from_subquery(bounded, Alias::new("bounded"))
        .to_owned();
    let counted = db
        .query_one(StatementBuilder::build(&query, &db.get_database_backend()))
        .await?;
    let total: i64 = counted.map_or(Ok(0), |row| row.try_get("", TOTAL))?;
    Ok(u64::try_from(total).unwrap_or_default())
}
