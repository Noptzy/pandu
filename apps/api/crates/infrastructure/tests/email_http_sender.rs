use std::time::{Duration, Instant};

use pandu_domain::ports::{EmailError, EmailMessage, EmailSender};
use pandu_domain::user::Email;
use pandu_infrastructure::config::Secret;
use pandu_infrastructure::email::HttpSender;
use pandu_testkit::{ApiBehavior, FakeEmailApi, LEAKY_BODY, capture_logs};

fn message() -> EmailMessage {
    EmailMessage {
        to: Email::parse("rani@kopisenja.id").unwrap(),
        subject: "Atur ulang kata sandi PANDU".to_owned(),
        text: "teks biasa".to_owned(),
        html: "<p>html</p>".to_owned(),
    }
}

fn sender_for(api: &FakeEmailApi, timeout: Duration) -> HttpSender {
    HttpSender::new(
        &Secret::new(api.url()),
        &Secret::new("re_kunci-rahasia"),
        "noreply@pandu.id",
        timeout,
    )
    .unwrap()
}

const SECONDS: Duration = Duration::from_secs(5);

#[tokio::test]
async fn posts_the_message_as_json_with_a_bearer_key() {
    let api = FakeEmailApi::start(ApiBehavior::Accept).await;

    let outcome = sender_for(&api, SECONDS).send(&message()).await;

    assert_eq!(outcome, Ok(()));
    let requests = api.requests();
    assert_eq!(requests.len(), 1);
    assert_eq!(
        requests[0].authorization.as_deref(),
        Some("Bearer re_kunci-rahasia")
    );
    assert_eq!(
        requests[0].body,
        serde_json::json!({
            "from": "PANDU <noreply@pandu.id>",
            "to": ["rani@kopisenja.id"],
            "subject": "Atur ulang kata sandi PANDU",
            "html": "<p>html</p>",
            "text": "teks biasa"
        })
    );
}

#[tokio::test]
async fn special_characters_travel_as_proper_utf8_json() {
    let api = FakeEmailApi::start(ApiBehavior::Accept).await;
    let mut message = message();
    message.subject = "Sandi ☕ Ñandú \"kutip\" \\ 🍜".to_owned();

    sender_for(&api, SECONDS).send(&message).await.unwrap();

    assert_eq!(
        api.requests()[0].body["subject"],
        "Sandi ☕ Ñandú \"kutip\" \\ 🍜"
    );
}

#[tokio::test]
async fn client_and_server_errors_are_rejected_without_leaking_the_body() {
    for status in [400, 401, 403, 404, 422, 429, 500, 502, 503] {
        let api = FakeEmailApi::start(ApiBehavior::Status(status)).await;

        let outcome = sender_for(&api, SECONDS).send(&message()).await;

        assert_eq!(outcome, Err(EmailError::Rejected), "{status}");
        let shown = format!("{outcome:?}{}", outcome.unwrap_err());
        assert!(!shown.contains("rahasia"), "{status}");
        assert!(!shown.contains(LEAKY_BODY), "{status}");
    }
}

#[tokio::test]
async fn any_success_status_counts_even_when_the_reply_body_is_broken_json() {
    let api = FakeEmailApi::start(ApiBehavior::BrokenJson).await;

    let outcome = sender_for(&api, SECONDS).send(&message()).await;

    assert_eq!(outcome, Ok(()));
}

#[tokio::test]
async fn a_slow_service_hits_the_deadline_and_is_timed_out() {
    let api = FakeEmailApi::start(ApiBehavior::Slow(Duration::from_secs(30))).await;
    let started = Instant::now();

    let outcome = sender_for(&api, Duration::from_millis(300))
        .send(&message())
        .await;

    assert_eq!(outcome, Err(EmailError::TimedOut));
    assert!(started.elapsed() < Duration::from_secs(5));
}

#[tokio::test]
async fn redirects_are_never_followed_so_the_key_cannot_be_forwarded() {
    let api = FakeEmailApi::start(ApiBehavior::Redirect).await;

    let outcome = sender_for(&api, SECONDS).send(&message()).await;

    assert_eq!(outcome, Err(EmailError::Rejected));
    assert_eq!(api.requests().len(), 1);
}

#[tokio::test]
async fn every_request_names_the_client_that_sent_it() {
    let api = FakeEmailApi::start(ApiBehavior::Accept).await;

    sender_for(&api, SECONDS).send(&message()).await.unwrap();

    let agent = api.requests()[0].user_agent.clone().unwrap();
    assert!(agent.starts_with("pandu-api/"), "{agent}");
}

#[tokio::test]
async fn nobody_listening_is_unreachable_and_the_log_says_why_without_secrets() {
    let (logs, _guard) = capture_logs();
    let closed = {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        listener.local_addr().unwrap()
    };
    let sender = HttpSender::new(
        &Secret::new(format!("http://{closed}/emails")),
        &Secret::new("re_kunci-rahasia"),
        "noreply@pandu.id",
        SECONDS,
    )
    .unwrap();

    let outcome = sender.send(&message()).await;

    assert_eq!(outcome, Err(EmailError::Unreachable));
    assert!(!format!("{outcome:?}").contains("kunci"));
    let text = logs.text();
    assert!(text.contains("layanan email tidak bisa dijangkau"));
    assert!(text.contains("cause="));
    for secret in [
        "re_kunci-rahasia",
        "rani@kopisenja.id",
        "teks biasa",
        "/emails",
    ] {
        assert!(!text.contains(secret), "{secret} leaked");
    }
}

#[test]
fn the_default_deadline_is_ten_seconds() {
    assert_eq!(
        pandu_infrastructure::email::http_sender::SEND_TIMEOUT,
        Duration::from_secs(10)
    );
}
