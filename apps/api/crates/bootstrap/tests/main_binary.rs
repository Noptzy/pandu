#[path = "common/paths.rs"]
mod paths;
#[path = "common/temp_dir.rs"]
mod temp_dir;

use std::path::Path;
use std::process::Output;

use tokio::process::Command;

async fn run_with(database_url: Option<&str>, seed_dir: &Path) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_pandu-bootstrap"));
    command.env("PANDU_SEED_DIR", seed_dir);
    match database_url {
        Some(url) => command.env("DATABASE_URL", url),
        None => command.env_remove("DATABASE_URL"),
    };
    command.output().await.expect("binary starts")
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[tokio::test]
async fn exits_with_an_error_naming_the_missing_variable() {
    let output = run_with(None, &paths::real_seed_dir()).await;
    assert!(!output.status.success());
    assert!(stderr(&output).contains("DATABASE_URL"));
}

#[tokio::test]
async fn exits_with_an_error_when_the_variable_is_empty() {
    let output = run_with(Some(""), &paths::real_seed_dir()).await;
    assert!(!output.status.success());
    assert!(stderr(&output).contains("DATABASE_URL"));
}

#[tokio::test]
async fn exits_with_an_error_naming_the_missing_seed_file() {
    let empty = temp_dir::TempDir::new("binary-empty");
    let output = run_with(
        Some("postgres://postgres:x@127.0.0.1:1/postgres"),
        empty.path(),
    )
    .await;
    assert!(!output.status.success());
    assert!(stderr(&output).contains("areas.geojson"));
}

#[tokio::test]
async fn exits_with_an_error_naming_the_malformed_seed_file() {
    let seed = temp_dir::TempDir::new("binary-malformed");
    seed.write("areas.geojson", "{");
    seed.write("area-facts.json", "[]");
    seed.write("fnb-points.geojson", "{}");
    seed.write("crowd-pullers.geojson", "{}");
    let output = run_with(
        Some("postgres://postgres:x@127.0.0.1:1/postgres"),
        seed.path(),
    )
    .await;
    assert!(!output.status.success());
    assert!(stderr(&output).contains("areas.geojson"));
}

#[cfg(feature = "integration")]
#[tokio::test]
async fn running_twice_against_the_same_database_keeps_the_counts() {
    use sea_orm::{ConnectionTrait, DbBackend, Statement};

    let postgres = pandu_testkit::start_postgres()
        .await
        .expect("postgres container starts");
    let seed_dir = paths::real_seed_dir();
    assert!(
        run_with(Some(&postgres.url), &seed_dir)
            .await
            .status
            .success()
    );
    assert!(
        run_with(Some(&postgres.url), &seed_dir)
            .await
            .status
            .success()
    );
    let sql = "SELECT (SELECT count(*) FROM area) || '/' || (SELECT count(*) FROM area_factor) || '/' || (SELECT count(*) FROM fnb_point) || '/' || (SELECT count(*) FROM crowd_puller)";
    let row = postgres
        .connection
        .query_one(Statement::from_string(DbBackend::Postgres, sql))
        .await
        .expect("query runs")
        .expect("row exists");
    let counts: String = row.try_get_by_index(0).expect("value reads");
    assert_eq!(counts, "30/60/5775/2161");
}
