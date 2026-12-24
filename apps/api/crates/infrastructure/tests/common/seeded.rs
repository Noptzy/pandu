use std::path::PathBuf;

use pandu_bootstrap::loaders::run_all;
use pandu_bootstrap::seed_files::read_seed;
use pandu_testkit::{TestPostgres, start_postgres};

pub async fn seeded_postgres() -> TestPostgres {
    let postgres = start_postgres().await.expect("postgres container starts");
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../bootstrap/seed");
    let seed = read_seed(&dir).await.expect("real seed loads");
    run_all(&postgres.connection, &seed)
        .await
        .expect("seed loads into the database");
    postgres
}
