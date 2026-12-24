use pandu_testkit::{TestPostgres, start_postgres};
use sea_orm_migration::sea_orm::{ConnectionTrait, DbBackend, DbErr, Statement};

pub const USER: &str = "00000000-0000-0000-0000-000000000001";
pub const BUSINESS: &str = "00000000-0000-0000-0000-0000000000a1";

pub async fn run(postgres: &TestPostgres, sql: &str) -> Result<(), DbErr> {
    postgres.admin.execute_unprepared(sql).await.map(|_| ())
}

pub async fn count(postgres: &TestPostgres, from: &str) -> i64 {
    let sql = format!("SELECT count(*) AS value FROM {from}");
    let row = postgres
        .admin
        .query_one(Statement::from_string(DbBackend::Postgres, sql))
        .await
        .expect("query runs")
        .expect("query returns a row");
    row.try_get("", "value").expect("value is a bigint")
}

pub async fn with_owner() -> TestPostgres {
    let postgres = start_postgres().await.expect("postgres container starts");
    run(
        &postgres,
        &format!(
            "INSERT INTO \"user\" (id, name, email, password_hash) VALUES ('{USER}', 'Rani', 'rani@kopi.id', 'hash');
            INSERT INTO business (id, owner_id, name) VALUES ('{BUSINESS}', '{USER}', 'Kopi Senja')"
        ),
    )
    .await
    .expect("owner");
    postgres
}
