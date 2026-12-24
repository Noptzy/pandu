use std::time::Duration;

use pandu_testkit::{ApiBehavior, FakeEmailApi, LEAKY_BODY};
use serde_json::json;

async fn post(api: &FakeEmailApi, key: Option<&str>) -> raw_http::Reply {
    raw_http::post(&api.url(), key, &json!({"subject": "halo"}).to_string()).await
}

mod raw_http {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpStream;

    pub struct Reply {
        pub status: u16,
        pub body: String,
        pub head: String,
    }

    pub async fn post(url: &str, key: Option<&str>, body: &str) -> Reply {
        let address = url.trim_start_matches("http://").split('/').next().unwrap();
        let mut stream = TcpStream::connect(address).await.unwrap();
        let auth = key.map_or(String::new(), |key| {
            format!("Authorization: Bearer {key}\r\n")
        });
        let request = format!(
            "POST /emails HTTP/1.1\r\nHost: {address}\r\n{auth}Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        stream.write_all(request.as_bytes()).await.unwrap();
        let mut raw = String::new();
        stream.read_to_string(&mut raw).await.unwrap();
        let (head, body) = raw.split_once("\r\n\r\n").unwrap_or((&raw, ""));
        let status = head.split(' ').nth(1).unwrap().parse().unwrap();
        Reply {
            status,
            body: body.to_owned(),
            head: head.to_owned(),
        }
    }
}

#[tokio::test]
async fn accepts_and_records_the_authorization_and_the_json_body() {
    let api = FakeEmailApi::start(ApiBehavior::Accept).await;

    let reply = post(&api, Some("re_kunci")).await;

    assert_eq!(reply.status, 200);
    let recorded = api.requests();
    assert_eq!(recorded.len(), 1);
    assert_eq!(
        recorded[0].authorization.as_deref(),
        Some("Bearer re_kunci")
    );
    assert_eq!(recorded[0].body["subject"], "halo");
}

#[tokio::test]
async fn a_request_without_credentials_is_still_recorded_as_such() {
    let api = FakeEmailApi::start(ApiBehavior::Accept).await;

    post(&api, None).await;

    assert_eq!(api.requests()[0].authorization, None);
}

#[tokio::test]
async fn a_chosen_status_comes_with_a_body_that_must_never_be_shown_to_anyone() {
    let api = FakeEmailApi::start(ApiBehavior::Status(503)).await;

    let reply = post(&api, Some("k")).await;

    assert_eq!(reply.status, 503);
    assert!(reply.body.contains("rahasia-internal-layanan"));
    assert!(LEAKY_BODY.contains("rahasia"));
}

#[tokio::test]
async fn a_broken_json_answer_is_still_a_200() {
    let api = FakeEmailApi::start(ApiBehavior::BrokenJson).await;

    let reply = post(&api, Some("k")).await;

    assert_eq!(reply.status, 200);
    assert!(serde_json::from_str::<serde_json::Value>(&reply.body).is_err());
}

#[tokio::test]
async fn a_redirect_points_somewhere_else() {
    let api = FakeEmailApi::start(ApiBehavior::Redirect).await;

    let reply = post(&api, Some("k")).await;

    assert_eq!(reply.status, 307);
    assert!(reply.head.to_lowercase().contains("location:"));
}

#[tokio::test]
async fn a_slow_answer_arrives_only_after_the_delay() {
    let api = FakeEmailApi::start(ApiBehavior::Slow(Duration::from_millis(400))).await;

    let early = tokio::time::timeout(Duration::from_millis(100), post(&api, Some("k"))).await;
    let late = tokio::time::timeout(Duration::from_secs(5), post(&api, Some("k"))).await;

    assert!(early.is_err());
    assert_eq!(late.unwrap().status, 200);
}
