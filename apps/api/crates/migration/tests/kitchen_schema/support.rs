use pandu_testkit::{TestPostgres, start_postgres};
use sea_orm_migration::sea_orm::{ConnectionTrait, DbBackend, DbErr, Statement};

pub const FIRST_BUSINESS: &str = "00000000-0000-0000-0000-0000000000a1";
pub const SECOND_BUSINESS: &str = "00000000-0000-0000-0000-0000000000a2";
pub const MENU_ITEM: &str = "00000000-0000-0000-0000-0000000000c1";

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

pub async fn rows_in(postgres: &TestPostgres, table: &str) -> i64 {
    count(postgres, &format!("SELECT count(*) AS value FROM {table}")).await
}

pub async fn table_exists(postgres: &TestPostgres, table: &str) -> bool {
    let sql = format!(
        "SELECT count(*) AS value FROM information_schema.tables WHERE table_schema = 'public' AND table_name = '{table}'"
    );
    count(postgres, &sql).await == 1
}

pub async fn two_businesses() -> TestPostgres {
    let postgres = start_postgres().await.expect("postgres container starts");
    for (number, business) in [(1, FIRST_BUSINESS), (2, SECOND_BUSINESS)] {
        let user = format!("00000000-0000-0000-0000-00000000000{number}");
        run(
            &postgres,
            &format!(
                "INSERT INTO \"user\" (id, name, email, password_hash) VALUES ('{user}', 'Rani', 'pemilik{number}@kopi.id', 'hash')"
            ),
        )
        .await
        .expect("user");
        run(
            &postgres,
            &format!(
                "INSERT INTO business (id, owner_id, name) VALUES ('{business}', '{user}', 'Kopi Senja')"
            ),
        )
        .await
        .expect("business");
    }
    postgres
}

pub struct Menu<'a> {
    pub business: &'a str,
    pub name: &'a str,
    pub category: &'a str,
    pub price: i64,
    pub cost: i64,
    pub stock: i32,
    pub shelf_life_days: i32,
    pub unit: &'a str,
}

impl Default for Menu<'_> {
    fn default() -> Self {
        Self {
            business: FIRST_BUSINESS,
            name: "Cappuccino",
            category: "minuman",
            price: 24_000,
            cost: 8_500,
            stock: 6,
            shelf_life_days: 1,
            unit: "gelas",
        }
    }
}

pub async fn insert_menu(postgres: &TestPostgres, id: &str, menu: Menu<'_>) -> Result<(), DbErr> {
    let Menu {
        business,
        name,
        category,
        price,
        cost,
        stock,
        shelf_life_days,
        unit,
    } = menu;
    let sql = format!(
        "INSERT INTO menu_item (id, business_id, name, category, price, cost, stock, shelf_life_days, unit) VALUES ({id}, '{business}', '{name}', '{category}', {price}, {cost}, {stock}, {shelf_life_days}, '{unit}')"
    );
    run(postgres, &sql).await
}

pub async fn insert_sale(
    postgres: &TestPostgres,
    business: &str,
    menu_item: &str,
    quantity: i32,
    revenue: i64,
) -> Result<(), DbErr> {
    let sql = format!(
        "INSERT INTO sale (id, business_id, menu_item_id, sold_on, quantity, revenue) VALUES (gen_random_uuid(), '{business}', '{menu_item}', '2026-12-16', {quantity}, {revenue})"
    );
    run(postgres, &sql).await
}
