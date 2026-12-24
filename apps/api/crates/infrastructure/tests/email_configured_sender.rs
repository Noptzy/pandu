use pandu_domain::ports::{EmailError, EmailMessage, EmailSender};
use pandu_domain::user::Email;
use pandu_infrastructure::config::{EmailConfig, Secret};
use pandu_infrastructure::email::{ConfiguredEmailSender, EmailSetupError};
use pandu_testkit::{ApiBehavior, FakeEmailApi, FakeSmtpServer, SmtpBehavior};

fn message() -> EmailMessage {
    EmailMessage {
        to: Email::parse("rani@kopisenja.id").unwrap(),
        subject: "Halo".to_owned(),
        text: "teks".to_owned(),
        html: "<p>html</p>".to_owned(),
    }
}

#[tokio::test]
async fn the_smtp_setting_builds_a_sender_that_talks_to_that_server() {
    let server = FakeSmtpServer::start(SmtpBehavior::Accept).await;
    let config = EmailConfig::Smtp {
        url: Secret::new(server.url()),
    };

    let sender = ConfiguredEmailSender::from_config(&config, "noreply@pandu.local").unwrap();

    assert_eq!(sender.send(&message()).await, Ok(()));
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    assert_eq!(server.transcripts().len(), 1);
}

#[tokio::test]
async fn the_http_setting_builds_a_sender_that_calls_that_service() {
    let api = FakeEmailApi::start(ApiBehavior::Accept).await;
    let config = EmailConfig::Http {
        api_url: Secret::new(api.url()),
        api_key: Secret::new("re_kunci"),
    };

    let sender = ConfiguredEmailSender::from_config(&config, "noreply@pandu.id").unwrap();

    assert_eq!(sender.send(&message()).await, Ok(()));
    assert_eq!(api.requests().len(), 1);
}

#[tokio::test]
async fn failures_come_through_the_chosen_adapter_unchanged() {
    let api = FakeEmailApi::start(ApiBehavior::Status(500)).await;
    let config = EmailConfig::Http {
        api_url: Secret::new(api.url()),
        api_key: Secret::new("re_kunci"),
    };

    let sender = ConfiguredEmailSender::from_config(&config, "noreply@pandu.id").unwrap();

    assert_eq!(sender.send(&message()).await, Err(EmailError::Rejected));
}

#[test]
fn an_smtp_url_without_a_usable_host_is_a_setup_error() {
    let config = EmailConfig::Smtp {
        url: Secret::new("smtp://"),
    };

    assert!(matches!(
        ConfiguredEmailSender::from_config(&config, "noreply@pandu.local"),
        Err(EmailSetupError)
    ));
    assert_eq!(
        EmailSetupError.to_string(),
        "pengaturan pengiriman email tidak bisa dipakai"
    );
}
