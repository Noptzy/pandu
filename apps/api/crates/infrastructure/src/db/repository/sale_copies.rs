use pandu_domain::StorageError;
use sea_orm::sea_query::extension::postgres::PgFunc;
use sea_orm::sea_query::{
    Alias, Expr, Func, OverStatement, Query, SelectStatement, SimpleExpr, WindowStatement,
};
use sea_orm::{
    ColumnTrait, ConnectionTrait, DbErr, EntityTrait, Order, QueryFilter, QueryOrder, QuerySelect,
    QueryTrait,
};
use uuid::Uuid;

use crate::db::entities::sale::{Column, Entity};
use crate::db::map_db_err::map_db_err;

const IDENTICAL: [Column; 4] = [
    Column::MenuItemId,
    Column::SoldOn,
    Column::Quantity,
    Column::Revenue,
];

fn oldest_first_within_identical_rows() -> WindowStatement {
    WindowStatement::new()
        .partition_by_columns(IDENTICAL.map(|column| (Entity, column)))
        .order_by((Entity, Column::CreatedAt), Order::Asc)
        .order_by((Entity, Column::Id), Order::Asc)
        .take()
}

#[must_use]
pub fn extra_copy_ids(business_id: Uuid) -> SelectStatement {
    let copy = Alias::new("copy");
    let numbered = Query::select()
        .column((Entity, Column::Id))
        .expr_window_as(
            Func::cust(Alias::new("row_number")),
            oldest_first_within_identical_rows(),
            copy.clone(),
        )
        .from(Entity)
        .and_where(Column::BusinessId.eq(business_id))
        .to_owned();
    Query::select()
        .column(Column::Id)
        .from_subquery(numbered, Alias::new("numbered"))
        .and_where(Expr::col(copy).gt(1))
        .to_owned()
}

fn one_of(ids: &[Uuid]) -> SimpleExpr {
    Expr::col((Entity, Column::Id)).eq(PgFunc::any(ids.to_vec()))
}

fn identical_columns() -> Expr {
    Expr::expr(Expr::tuple(
        IDENTICAL.map(|column| Expr::col((Entity, column)).into()),
    ))
}

async fn lock_groups_of<C: ConnectionTrait>(
    unit: &C,
    business_id: Uuid,
    ids: &[Uuid],
) -> Result<(), DbErr> {
    let wanted_groups = Entity::find()
        .select_only()
        .columns(IDENTICAL)
        .filter(Column::BusinessId.eq(business_id))
        .filter(one_of(ids))
        .into_query();
    Entity::find()
        .select_only()
        .column(Column::Id)
        .filter(Column::BusinessId.eq(business_id))
        .filter(identical_columns().in_subquery(wanted_groups))
        .order_by_asc(Column::Id)
        .lock_exclusive()
        .into_tuple::<Uuid>()
        .all(unit)
        .await?;
    Ok(())
}

pub async fn delete_extra_copies<C: ConnectionTrait>(
    unit: &C,
    business_id: Uuid,
    ids: &[Uuid],
) -> Result<(), StorageError> {
    lock_groups_of(unit, business_id, ids)
        .await
        .map_err(|error| map_db_err(&error))?;
    Entity::delete_many()
        .filter(Column::BusinessId.eq(business_id))
        .filter(one_of(ids))
        .filter(Column::Id.in_subquery(extra_copy_ids(business_id)))
        .exec(unit)
        .await
        .map(|_| ())
        .map_err(|error| map_db_err(&error))
}
