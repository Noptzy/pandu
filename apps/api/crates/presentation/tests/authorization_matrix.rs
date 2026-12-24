#[path = "common/matrix_decisions.rs"]
mod matrix_decisions;
#[path = "common/matrix_kitchen.rs"]
mod matrix_kitchen;
#[path = "common/matrix_table.rs"]
mod matrix_table;

use std::collections::BTreeSet;

use axum_test::TestRequest;
use matrix_decisions::DECISION_ROWS;
use matrix_kitchen::KITCHEN_ROWS;
use matrix_table::{ACTORS, ROWS, Row};
use pandu_testkit::auth_server::{
    ORIGIN, assistant_fixture, expired_cookie, forged_cookie, malformed_cookie, other_cookie,
    owner_cookie,
};
use serde_json::Value;

fn rows() -> impl Iterator<Item = &'static Row> {
    ROWS.iter()
        .chain(DECISION_ROWS.iter())
        .chain(KITCHEN_ROWS.iter())
}

fn request(
    row: &Row,
    actor: usize,
    fixture: &pandu_testkit::auth_server::AuthFixture,
) -> TestRequest {
    let server = &fixture.server;
    let mut request = match row.method {
        "get" => server.get(row.url),
        "post" => server.post(row.url),
        "delete" => server.delete(row.url),
        "patch" => server.patch(row.url),
        _ => server.put(row.url),
    };
    let cookie = match actor {
        1 | 6..=8 => Some(owner_cookie()),
        2 => Some(other_cookie()),
        3 => Some(forged_cookie()),
        4 => Some(malformed_cookie()),
        5 => Some(expired_cookie()),
        _ => None,
    };
    if let Some(cookie) = cookie {
        request = request.add_header("cookie", cookie);
    }
    match actor {
        6 => {}
        7 => request = request.add_header("origin", "https://jahat.example"),
        _ => request = request.add_header("origin", ORIGIN),
    }
    match (actor, row.body.map(|build| build())) {
        (8, _) => request.text("bukan json").content_type("text/plain"),
        (_, Some(body)) => request.json(&body),
        (_, None) => request.content_type("application/json"),
    }
}

#[tokio::test]
async fn every_route_answers_every_kind_of_caller_with_exactly_the_expected_status() {
    for row in rows() {
        for (actor, expected) in row.expected.iter().enumerate() {
            let fixture = assistant_fixture();

            let response = request(row, actor, &fixture).await;

            assert_eq!(
                response.status_code().as_u16(),
                *expected,
                "{} {} sebagai {}",
                row.method,
                row.spec_path,
                ACTORS[actor]
            );
        }
    }
}

#[tokio::test]
async fn a_route_without_a_row_in_the_matrix_fails_this_test() {
    let document = assistant_fixture()
        .server
        .get("/api/openapi.json")
        .await
        .json::<Value>();
    let mut routed = BTreeSet::new();
    for (path, item) in document["paths"].as_object().unwrap() {
        for method in item.as_object().unwrap().keys() {
            routed.insert((method.clone(), path.clone()));
        }
    }

    let covered: BTreeSet<(String, String)> = rows()
        .map(|row| (row.method.to_owned(), row.spec_path.to_owned()))
        .collect();

    assert_eq!(routed, covered);
}

#[tokio::test]
async fn every_problem_a_caller_can_get_is_problem_json_with_a_code() {
    for row in rows() {
        for actor in 0..ACTORS.len() {
            let fixture = assistant_fixture();

            let response = request(row, actor, &fixture).await;

            if response.status_code().as_u16() >= 400 {
                response.assert_header("content-type", "application/problem+json");
                assert!(response.json::<Value>()["code"].is_string());
            }
        }
    }
}
