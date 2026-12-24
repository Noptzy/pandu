use std::net::TcpListener;

use pandu_infrastructure::config::{EmailConfig, Secret, WorkerConfig};
use pandu_worker::wiring::{WiringError, email_delivery};

fn config(database_url: &str, smtp_url: &str) -> WorkerConfig {
    WorkerConfig {
        database_url: Secret::new(database_url),
        public_origin: "http://localhost:5180".to_owned(),
        email: EmailConfig::Smtp {
            url: Secret::new(smtp_url),
        },
        email_from: "noreply@pandu.local".to_owned(),
        log_filter: "info".to_owned(),
    }
}

fn closed_port() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a free port exists");
    let address = listener.local_addr().expect("address is known").to_string();
    drop(listener);
    address
}

#[tokio::test]
async fn an_unreachable_database_is_named_by_host_and_port_only() {
    let address = closed_port();
    let url = format!("postgres://pandu:leaky-db-password@{address}/pandu");

    let error = email_delivery(&config(&url, "smtp://127.0.0.1:1025"))
        .await
        .err()
        .expect("fails");

    assert_eq!(error, WiringError::Database(address));
    assert!(!error.to_string().contains("leaky-db-password"));
}

#[tokio::test]
async fn an_unusable_email_setting_never_prints_the_value() {
    let settings = config(
        "postgres://127.0.0.1:1/x",
        "smtp://rahasia-tanpa-port-valid:abc",
    );

    let error = email_delivery(&settings).await.err().expect("fails");

    assert_eq!(error, WiringError::Email);
    assert!(!error.to_string().contains("rahasia"));
}

#[cfg(feature = "integration")]
mod with_containers {
    use chrono::Utc;
    use pandu_application::auth::Delivery;
    use pandu_domain::ports::{EmailOutbox, EmailRequest};
    use pandu_domain::user::UserRepository;
    use pandu_infrastructure::db::repository::{SeaOrmEmailOutbox, SeaOrmUserRepository};
    use pandu_testkit::{FakeSmtpServer, SmtpBehavior, sample_account, start_postgres};
    use uuid::Uuid;

    use super::*;

    #[tokio::test]
    async fn a_queued_link_travels_from_postgres_to_the_mail_server_once() {
        let postgres = start_postgres().await.expect("postgres starts");
        let smtp = FakeSmtpServer::start(SmtpBehavior::Accept).await;
        let account = sample_account("rani@kopi.id", "Kopi Senja");
        SeaOrmUserRepository::new(postgres.connection.clone())
            .register(&account)
            .await
            .unwrap();
        let request = EmailRequest::ResetLink {
            email: account.user.email().clone(),
        };
        SeaOrmEmailOutbox::new(postgres.connection.clone())
            .enqueue(Uuid::now_v7(), &request, Utc::now())
            .await
            .unwrap();
        let delivery = email_delivery(&config(&postgres.url, &smtp.url()))
            .await
            .expect("connects");

        let first = delivery.execute().await;
        let second = delivery.execute().await;

        assert_eq!(first, Ok(Delivery::Finished));
        assert_eq!(second, Ok(Delivery::Idle));
    }
}
