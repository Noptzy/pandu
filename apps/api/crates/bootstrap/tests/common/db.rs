use sea_orm::{ConnectionTrait, DatabaseConnection, DbBackend, Statement, TryGetable};

pub async fn scalar<T: TryGetable>(connection: &DatabaseConnection, sql: &str) -> T {
    let statement = Statement::from_string(DbBackend::Postgres, sql);
    let row = connection
        .query_one(statement)
        .await
        .expect("query runs")
        .expect("query returns a row");
    row.try_get_by_index(0).expect("value is read")
}

pub async fn count(connection: &DatabaseConnection, table: &str) -> i64 {
    scalar(connection, &format!("SELECT count(*) FROM {table}")).await
}
