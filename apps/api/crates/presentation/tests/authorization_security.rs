use axum_test::{TestRequest, TestServer};
use pandu_domain::ports::Clock;
use pandu_domain::session::Session;
use pandu_testkit::FakeTokenGenerator;
use pandu_testkit::auth_server::{AuthFixture, ORIGIN, auth_fixture, cookie_of};
use serde_json::{Value, json};
use uuid::Uuid;

const GHOST_SESSION: usize = 104;

struct Operation {
    method: String,
    url: String,
    requires_session: bool,
}

fn requires_session(operation: &Value) -> bool {
    operation["security"].as_array().is_some_and(|choices| {
        !choices.is_empty()
            && choices
                .iter()
                .all(|choice| choice.as_object().is_some_and(|scheme| !scheme.is_empty()))
    })
}

fn concrete(path: &str) -> String {
    let segments: Vec<&str> = path
        .split('/')
        .map(|part| if part.starts_with('{') { "1" } else { part })
        .collect();
    format!("/api{}", segments.join("/"))
}

async fn operations(server: &TestServer) -> Vec<Operation> {
    let document = server.get("/api/openapi.json").await.json::<Value>();
    let mut found = Vec::new();
    for (path, item) in document["paths"].as_object().unwrap() {
        for (method, operation) in item.as_object().unwrap() {
            found.push(Operation {
                method: method.clone(),
                url: concrete(path),
                requires_session: requires_session(operation),
            });
        }
    }
    found
}

fn call(server: &TestServer, operation: &Operation) -> TestRequest {
    let url = operation.url.as_str();
    let request = match operation.method.as_str() {
        "get" => server.get(url),
        "post" => server.post(url),
        "put" => server.put(url),
        "patch" => server.patch(url),
        "delete" => server.delete(url),
        other => panic!("unknown method {other}"),
    };
    let request = request.add_header("origin", ORIGIN);
    if operation.method == "get" {
        request
    } else {
        request.json(&json!({}))
    }
}

fn seed_ghost(fixture: &AuthFixture) {
    let session = Session::start(Uuid::new_v4(), Uuid::new_v4(), fixture.ports.clock.now());
    fixture.ports.sessions.seed(
        &FakeTokenGenerator::token(GHOST_SESSION),
        session,
        std::time::Duration::from_mins(30),
    );
}

#[tokio::test]
async fn every_operation_that_declares_security_refuses_anonymous_and_deleted_accounts() {
    let fixture = auth_fixture();
    let guarded: Vec<Operation> = operations(&fixture.server)
        .await
        .into_iter()
        .filter(|operation| operation.requires_session)
        .collect();
    assert!(guarded.len() >= 5);

    for operation in &guarded {
        for cookie in [None, Some(cookie_of(GHOST_SESSION))] {
            let fixture = auth_fixture();
            seed_ghost(&fixture);
            let mut request = call(&fixture.server, operation);
            let actor = if cookie.is_some() {
                "akun terhapus"
            } else {
                "anonim"
            };
            if let Some(cookie) = cookie {
                request = request.add_header("cookie", cookie);
            }

            let response = request.await;

            assert_eq!(
                response.status_code().as_u16(),
                401,
                "{} {} sebagai {actor}",
                operation.method,
                operation.url
            );
        }
    }
}

#[tokio::test]
async fn an_operation_that_declares_no_security_never_demands_a_session() {
    let fixture = auth_fixture();

    for operation in operations(&fixture.server).await {
        if operation.requires_session {
            continue;
        }
        let response = call(&auth_fixture().server, &operation).await;

        assert_ne!(
            response.status_code().as_u16(),
            401,
            "{} {}",
            operation.method,
            operation.url
        );
    }
}
