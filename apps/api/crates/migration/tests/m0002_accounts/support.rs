use pandu_testkit::{TestPostgres, start_postgres};
use sea_orm_migration::sea_orm::{ConnectionTrait, DbBackend, DbErr, Statement};

pub const FIRST_USER: &str = "00000000-0000-0000-0000-000000000001";
pub const SECOND_USER: &str = "00000000-0000-0000-0000-000000000002";
pub const FIRST_BUSINESS: &str = "00000000-0000-0000-0000-0000000000a1";
pub const SECOND_BUSINESS: &str = "00000000-0000-0000-0000-0000000000a2";

pub async fn started() -> TestPostgres {
    start_postgres().await.expect("postgres container starts")
}

pub async fn run(postgres: &TestPostgres, sql: &str) -> Result<(), DbErr> {
    postgres.admin.execute_unprepared(sql).await.map(|_| ())
}

pub async fn count(postgres: &TestPostgres, sql: &str) -> i64 {
    let row = postgres
        .admin
        .query_one(Statement::from_string(DbBackend::Postgres, sql))
        .await
        .expect("query runs")
        .expect("query returns a row");
    row.try_get("", "value").expect("value is a bigint")
}

pub async fn table_exists(postgres: &TestPostgres, table: &str) -> bool {
    let sql = format!(
        "SELECT count(*) AS value FROM information_schema.tables WHERE table_schema = 'public' AND table_name = '{table}'"
    );
    count(postgres, &sql).await == 1
}

pub async fn insert_user(postgres: &TestPostgres, id: &str, email: &str) -> Result<(), DbErr> {
    let sql = format!(
        "INSERT INTO \"user\" (id, name, email, password_hash) VALUES ('{id}', 'Rani Lestari', '{email}', '$argon2id$hash')"
    );
    run(postgres, &sql).await
}

pub async fn insert_area(postgres: &TestPostgres, id: i16) -> Result<(), DbErr> {
    let sql = format!(
        "INSERT INTO area (id, name, population, area_m2, count_cafe, count_restaurant, count_snack, geometry) VALUES ({id}, 'Kecamatan {id}', 1, 1, 0, 0, 0, '{{}}')"
    );
    run(postgres, &sql).await
}

pub async fn insert_business(postgres: &TestPostgres, id: &str, owner: &str) -> Result<(), DbErr> {
    let sql = format!(
        "INSERT INTO business (id, owner_id, name) VALUES ('{id}', '{owner}', 'Kopi Senja')"
    );
    run(postgres, &sql).await
}
