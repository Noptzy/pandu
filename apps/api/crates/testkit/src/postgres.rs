use pandu_migration::Migrator;
use sea_orm::{ConnectOptions, ConnectionTrait, Database, DatabaseConnection, DbErr};
use sea_orm_migration::MigratorTrait;
use testcontainers_modules::{
    postgres::Postgres,
    testcontainers::{ContainerAsync, ImageExt, runners::AsyncRunner},
};

use crate::error::TestkitError;

const POSTGRES_TAG: &str = "17-alpine";
const POSTGRES_PORT: u16 = 5432;
const MAX_CONNECTIONS: u32 = 5;

const APP_ROLE: &str = "pandu_app";
const CREATE_APP_ROLE: &str = "
CREATE ROLE pandu_app LOGIN NOSUPERUSER PASSWORD 'pandu_app';
GRANT USAGE ON SCHEMA public TO pandu_app;
GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA public TO pandu_app;
GRANT USAGE, SELECT ON ALL SEQUENCES IN SCHEMA public TO pandu_app;
";

pub struct TestPostgres {
    pub connection: DatabaseConnection,
    pub admin: DatabaseConnection,
    pub url: String,
    container: ContainerAsync<Postgres>,
}

impl TestPostgres {
    pub async fn pause(&self) -> Result<(), TestkitError> {
        self.container.pause().await?;
        Ok(())
    }

    pub async fn unpause(&self) -> Result<(), TestkitError> {
        self.container.unpause().await?;
        Ok(())
    }
}

pub async fn start_postgres() -> Result<TestPostgres, TestkitError> {
    let container = Postgres::default().with_tag(POSTGRES_TAG).start().await?;
    let host = container.get_host().await?;
    let port = container.get_host_port_ipv4(POSTGRES_PORT).await?;
    let address = format!("{host}:{port}/postgres");
    let admin = connect(&format!("postgres://postgres:postgres@{address}")).await?;
    Migrator::up(&admin, None).await?;
    admin.execute_unprepared(CREATE_APP_ROLE).await?;
    let url = format!("postgres://{APP_ROLE}:{APP_ROLE}@{address}");
    Ok(TestPostgres {
        connection: connect(&url).await?,
        admin,
        url,
        container,
    })
}

async fn connect(url: &str) -> Result<DatabaseConnection, DbErr> {
    let options = ConnectOptions::new(url)
        .max_connections(MAX_CONNECTIONS)
        .sqlx_logging(false)
        .to_owned();
    Database::connect(options).await
}
