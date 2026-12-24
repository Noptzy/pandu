#![forbid(unsafe_code)]

use pandu_migration::Migrator;
use sea_orm_migration::cli::run_cli;

#[tokio::main]
async fn main() {
    run_cli(Migrator).await;
}
