use axum::http::StatusCode;
use pandu_domain::StorageError;
use pandu_testkit::auth_server::{auth_fixture, forged_cookie, other_cookie, owner_cookie};
use serde_json::{Value, json};

#[tokio::test]
async fn a_new_business_has_no_answers_and_is_not_onboarded() {
    let fixture = auth_fixture();

    let response = fixture
        .server
        .get("/api/business")
        .add_header("cookie", owner_cookie())
        .await;

    response.assert_status_ok();
    response.assert_header("cache-control", "no-store");
    assert_eq!(
        response.json::<Value>(),
        json!({"data": {
            "id": fixture.owner.business.id(),
            "name": "Kopi Senja",
            "stage": null,
            "areaId": null,
            "fnbType": null,
            "customers": [],
            "priceRange": null,
            "onboarded": false
        }})
    );
}

#[tokio::test]
async fn each_owner_reads_only_their_own_business() {
    let fixture = auth_fixture();

    let mine = fixture
        .server
        .get("/api/business")
        .add_header("cookie", owner_cookie())
        .await
        .json::<Value>();
    let theirs = fixture
        .server
        .get("/api/business")
        .add_header("cookie", other_cookie())
        .await
        .json::<Value>();

    assert_eq!(mine["data"]["name"], "Kopi Senja");
    assert_eq!(theirs["data"]["name"], "Warung Budi");
    assert_ne!(mine["data"]["id"], theirs["data"]["id"]);
}

#[tokio::test]
async fn there_is_no_way_to_name_another_business_in_the_address() {
    let fixture = auth_fixture();
    let other = fixture.other.business.id();

    for path in [
        format!("/api/business/{other}"),
        format!("/api/business?id={other}"),
    ] {
        let response = fixture
            .server
            .get(&path)
            .add_header("cookie", owner_cookie())
            .await;

        if path.contains('?') {
            assert_eq!(response.json::<Value>()["data"]["name"], "Kopi Senja");
        } else {
            response.assert_status(StatusCode::NOT_FOUND);
        }
    }
}

#[tokio::test]
async fn without_a_valid_session_it_is_401() {
    let fixture = auth_fixture();

    fixture
        .server
        .get("/api/business")
        .await
        .assert_status(StatusCode::UNAUTHORIZED);
    fixture
        .server
        .get("/api/business")
        .add_header("cookie", forged_cookie())
        .await
        .assert_status(StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn a_store_that_is_down_is_a_generic_503() {
    let fixture = auth_fixture();
    fixture
        .ports
        .users
        .fail_next_read_with(StorageError::Unavailable);

    let response = fixture
        .server
        .get("/api/business")
        .add_header("cookie", owner_cookie())
        .await;

    response.assert_status(StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(response.json::<Value>()["code"], "UNAVAILABLE");
}
