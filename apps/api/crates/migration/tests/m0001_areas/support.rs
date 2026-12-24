use pandu_migration::Migrator;
use pandu_testkit::{TestPostgres, start_postgres};
use sea_orm_migration::MigratorTrait;
use sea_orm_migration::sea_orm::{
    ConnectionTrait, DatabaseConnection, DbBackend, DbErr, Statement,
};

pub const TABLES: [&str; 4] = ["area", "area_factor", "fnb_point", "crowd_puller"];

const SQUARE: &str = "'{\"type\":\"Polygon\",\"coordinates\":[]}'";

pub async fn started() -> TestPostgres {
    start_postgres().await.expect("postgres container starts")
}

pub async fn run(connection: &DatabaseConnection, sql: &str) -> Result<(), DbErr> {
    connection.execute_unprepared(sql).await.map(|_| ())
}

pub async fn scalar<T: sea_orm_migration::sea_orm::TryGetable>(
    connection: &DatabaseConnection,
    sql: &str,
) -> T {
    let row = connection
        .query_one(Statement::from_string(DbBackend::Postgres, sql))
        .await
        .expect("query runs")
        .expect("row exists");
    row.try_get_by_index(0).expect("value reads")
}

pub async fn table_exists(connection: &DatabaseConnection, table: &str) -> bool {
    scalar(
        connection,
        &format!("SELECT to_regclass('public.{table}') IS NOT NULL"),
    )
    .await
}

pub async fn count(connection: &DatabaseConnection, table: &str) -> i64 {
    scalar(connection, &format!("SELECT count(*) FROM {table}")).await
}

pub async fn roll_back_and_forward(connection: &DatabaseConnection) {
    Migrator::down(connection, None)
        .await
        .expect("down succeeds");
    Migrator::up(connection, None).await.expect("up succeeds");
}

pub fn area(id: i32, name: &str) -> String {
    area_with(id, name, "10, 1500000, 1, 1, 1", SQUARE)
}

pub fn area_with(id: i32, name: &str, numbers: &str, geometry: &str) -> String {
    format!(
        "INSERT INTO area (id, name, population, area_m2, count_cafe, count_restaurant, count_snack, geometry) \
         VALUES ({id}, '{name}', {numbers}, {geometry})"
    )
}

pub fn factor(
    area_id: i32,
    profile: &str,
    factor_d: i32,
    competitors: i32,
    certain: i32,
) -> String {
    format!(
        "INSERT INTO area_factor (area_id, profile, factor_d, factor_f, factor_p, factor_k, factor_a, factor_g, \
         confidence, competitors, competitors_certain, potential_customers, reasons, risks) \
         VALUES ({area_id}, '{profile}', {factor_d}, 0, 0, 0, 0, 0, 'Tinggi', {competitors}, {certain}, 5, \
         ARRAY['a'], ARRAY[]::text[])"
    )
}

pub fn point(
    table: &str,
    label_column: &str,
    label: &str,
    name: &str,
    lon: f64,
    lat: f64,
) -> String {
    format!(
        "INSERT INTO {table} ({label_column}, name, lon, lat) VALUES ('{label}', '{name}', {lon}, {lat})"
    )
}
