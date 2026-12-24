use axum::http::StatusCode;
use pandu_domain::StorageError;
use pandu_domain::business::BusinessWriteError;
use pandu_testkit::auth_server::{ORIGIN, auth_fixture, other_cookie, owner_cookie};
use serde_json::{Value, json};

fn answers() -> Value {
    json!({
        "name": "Kopi Senja Baru",
        "stage": "jalan",
        "areaId": 12,
        "fnbType": "kopi",
        "customers": ["mahasiswa", "pekerja_kantor"],
        "priceRange": "menengah"
    })
}

#[tokio::test]
async fn saves_the_answers_and_a_later_read_shows_them_onboarded() {
    let fixture = auth_fixture();

    let response = fixture
        .server
        .put("/api/business")
        .add_header("origin", ORIGIN)
        .add_header("cookie", owner_cookie())
        .json(&answers())
        .await;

    response.assert_status_ok();
    assert_eq!(
        response.json::<Value>()["data"],
        json!({
            "id": fixture.owner.business.id(),
            "name": "Kopi Senja Baru",
            "stage": "jalan",
            "areaId": 12,
            "fnbType": "kopi",
            "customers": ["mahasiswa", "pekerja_kantor"],
            "priceRange": "menengah",
            "onboarded": true
        })
    );
    let me = fixture
        .server
        .get("/api/auth/me")
        .add_header("cookie", owner_cookie())
        .await
        .json::<Value>();
    assert_eq!(me["data"]["onboarded"], true);
    assert_eq!(me["data"]["business"]["name"], "Kopi Senja Baru");
}

#[tokio::test]
async fn updating_changes_only_the_callers_business() {
    let fixture = auth_fixture();

    fixture
        .server
        .put("/api/business")
        .add_header("origin", ORIGIN)
        .add_header("cookie", other_cookie())
        .json(&answers())
        .await
        .assert_status_ok();

    let mine = fixture
        .server
        .get("/api/business")
        .add_header("cookie", owner_cookie())
        .await
        .json::<Value>();
    assert_eq!(mine["data"]["name"], "Kopi Senja");
    assert_eq!(mine["data"]["onboarded"], false);
}

#[tokio::test]
async fn a_planning_business_has_no_area_and_may_pick_nobody() {
    let fixture = auth_fixture();
    let mut payload = answers();
    payload["stage"] = json!("baru");
    payload["areaId"] = Value::Null;
    payload["customers"] = json!([]);

    let response = fixture
        .server
        .put("/api/business")
        .add_header("origin", ORIGIN)
        .add_header("cookie", owner_cookie())
        .json(&payload)
        .await;

    response.assert_status_ok();
    assert_eq!(response.json::<Value>()["data"]["onboarded"], true);
}

#[tokio::test]
async fn a_store_that_fails_changes_nothing_and_says_so_generically() {
    let fixture = auth_fixture();
    fixture
        .ports
        .users
        .fail_next_update_with(BusinessWriteError::Storage(StorageError::Unavailable));

    let response = fixture
        .server
        .put("/api/business")
        .add_header("origin", ORIGIN)
        .add_header("cookie", owner_cookie())
        .json(&answers())
        .await;

    response.assert_status(StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(
        fixture.ports.users.accounts()[0].business,
        fixture.owner.business
    );
}
