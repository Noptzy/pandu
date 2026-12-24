use std::net::TcpListener;
use std::time::{Duration, Instant};

use pandu_domain::StorageError;
use pandu_infrastructure::db::connection::{ACQUIRE_TIMEOUT, DEFAULT_MAX_CONNECTIONS, connect};

const GIVE_UP_WITHIN: Duration = Duration::from_secs(8);

fn closed_port_url() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a free port exists");
    let port = listener.local_addr().expect("address is known").port();
    drop(listener);
    format!("postgres://pandu:rahasia@127.0.0.1:{port}/pandu")
}

#[tokio::test]
async fn a_closed_port_is_unavailable_and_fails_within_the_deadline() {
    let started = Instant::now();
    let result = connect(&closed_port_url()).await;
    assert_eq!(result.err(), Some(StorageError::Unavailable));
    assert!(started.elapsed() < GIVE_UP_WITHIN);
}

#[tokio::test]
async fn addresses_that_are_not_postgres_urls_are_rejected() {
    for url in ["", "bukan url", "mysql://u:p@127.0.0.1/db", "postgres://"] {
        assert!(connect(url).await.is_err(), "{url:?}");
    }
}

#[test]
fn waiting_for_a_connection_is_capped_at_five_seconds_over_five_connections() {
    assert_eq!(ACQUIRE_TIMEOUT, Duration::from_secs(5));
    assert_eq!(DEFAULT_MAX_CONNECTIONS, 5);
}

#[cfg(feature = "integration")]
mod with_postgres {
    use pandu_infrastructure::db::connection::{connect_with, ping};
    use pandu_testkit::start_postgres;
    use sea_orm::{ConnectionTrait, Statement, TransactionTrait};

    use super::*;

    #[tokio::test]
    async fn connects_and_applies_a_five_second_statement_timeout() {
        let postgres = start_postgres().await.expect("postgres starts");
        let connection = connect(&postgres.url).await.expect("connects");
        let row = connection
            .query_one(Statement::from_string(
                connection.get_database_backend(),
                "SHOW statement_timeout",
            ))
            .await
            .expect("query runs")
            .expect("one row");
        let value: String = row.try_get_by_index(0).expect("text value");
        assert_eq!(value, "5s");
    }

    #[tokio::test]
    async fn a_wrong_password_is_unavailable_without_echoing_it() {
        let postgres = start_postgres().await.expect("postgres starts");
        let url = postgres
            .url
            .replace("pandu_app:pandu_app@", "pandu_app:salah-sekali@");
        assert_eq!(connect(&url).await.err(), Some(StorageError::Unavailable));
    }

    fn statement(sql: &str) -> Statement {
        Statement::from_string(sea_orm::DatabaseBackend::Postgres, sql)
    }

    #[tokio::test]
    async fn a_slow_query_is_cancelled_after_five_seconds() {
        let postgres = start_postgres().await.expect("postgres starts");
        let connection = connect(&postgres.url).await.expect("connects");
        let started = Instant::now();
        let result = connection.query_one(statement("SELECT pg_sleep(30)")).await;
        assert!(result.is_err());
        assert!(started.elapsed() >= Duration::from_secs(4));
        assert!(started.elapsed() < GIVE_UP_WITHIN);
        assert_eq!(ping(&connection).await, Ok(()));
    }

    #[tokio::test]
    async fn an_exhausted_pool_gives_up_after_five_seconds_and_recovers() {
        let postgres = start_postgres().await.expect("postgres starts");
        let connection = connect_with(&postgres.url, 1).await.expect("connects");
        let held = connection.begin().await.expect("takes the only connection");
        let started = Instant::now();
        assert_eq!(ping(&connection).await, Err(StorageError::Unavailable));
        assert!(started.elapsed() >= Duration::from_secs(4));
        assert!(started.elapsed() < GIVE_UP_WITHIN);
        held.rollback().await.expect("releases");
        assert_eq!(ping(&connection).await, Ok(()));
    }

    #[tokio::test]
    async fn ping_fails_once_the_pool_is_closed() {
        let postgres = start_postgres().await.expect("postgres starts");
        let connection = connect(&postgres.url).await.expect("connects");
        assert_eq!(ping(&connection).await, Ok(()));
        connection.clone().close().await.expect("closes");
        assert_eq!(ping(&connection).await, Err(StorageError::Unavailable));
    }
}
