use std::sync::Arc;

use sea_orm::sea_query::{Alias, Expr, Func, Query};
use sea_orm::{ConnectionTrait, DatabaseConnection, DatabaseTransaction, DbErr, StatementBuilder};
use uuid::Uuid;

use super::in_tx::{Transient, in_tx};

pub const BUSINESS_SETTING: &str = "app.business_id";

pub async fn enter_business(
    transaction: &DatabaseTransaction,
    business_id: Uuid,
) -> Result<(), DbErr> {
    let set_for_this_transaction = Func::cust(Alias::new("set_config")).args([
        Expr::value(BUSINESS_SETTING),
        Expr::value(business_id.to_string()),
        Expr::value(true),
    ]);
    let query = Query::select().expr(set_for_this_transaction).to_owned();
    transaction
        .execute(StatementBuilder::build(
            &query,
            &transaction.get_database_backend(),
        ))
        .await?;
    Ok(())
}

pub async fn in_business_tx<T, E, W, F>(
    db: &DatabaseConnection,
    business_id: Uuid,
    work: W,
) -> Result<T, E>
where
    E: From<DbErr> + Transient,
    W: Fn(Arc<DatabaseTransaction>) -> F,
    F: Future<Output = Result<T, E>>,
{
    let work = &work;
    in_tx(db, |transaction| async move {
        enter_business(&transaction, business_id).await?;
        work(transaction).await
    })
    .await
}
