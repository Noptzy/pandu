use sea_orm::ColumnTrait;
use sea_orm::sea_query::{Alias, BinOper, Expr, OnConflict, SimpleExpr};

const DISTINCT_FROM: BinOper = BinOper::Custom("IS DISTINCT FROM");

pub fn update_when_changed<C: ColumnTrait>(
    keys: impl IntoIterator<Item = C>,
    values: &[C],
    updated_at: C,
) -> OnConflict {
    let stored = values
        .iter()
        .map(|column| Expr::col(column.as_column_ref()).into());
    let incoming = values
        .iter()
        .map(|column| Expr::col((Alias::new("excluded"), *column)).into());
    let is_changed = SimpleExpr::from(Expr::tuple(stored.collect::<Vec<_>>())).binary(
        DISTINCT_FROM,
        SimpleExpr::from(Expr::tuple(incoming.collect::<Vec<_>>())),
    );
    OnConflict::columns(keys)
        .update_columns(values.iter().copied())
        .value(updated_at, Expr::current_timestamp())
        .action_and_where(is_changed)
        .to_owned()
}
