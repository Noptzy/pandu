#[path = "common/signed.rs"]
mod signed;

use axum::http::StatusCode;
use pandu_domain::StorageError;
use pandu_domain::approval::ApprovalStatus;
use pandu_testkit::auth_server::{AuthFixture, auth_fixture, other_cookie, owner_cookie};
use pandu_testkit::decision_seed::SEEDED_APPROVAL_ID;
use serde_json::Value;
use signed::signed;

fn url(decision: &str) -> String {
    format!("/api/approvals/{SEEDED_APPROVAL_ID}/{decision}")
}

fn status(fixture: &AuthFixture) -> ApprovalStatus {
    fixture
        .decisions
        .approvals
        .get(SEEDED_APPROVAL_ID)
        .unwrap()
        .approval
        .status()
}

#[tokio::test]
async fn rejecting_marks_it_and_changes_no_data() {
    let fixture = auth_fixture();
    let before = fixture.decisions.watchlist.items();

    let response = signed(fixture.server.post(&url("reject")), owner_cookie()).await;

    response.assert_status_ok();
    let record = response.json::<Value>()["data"].clone();
    assert_eq!(record["status"], "rejected");
    assert_eq!(record["decidedByName"], "Rani Lestari");
    assert_eq!(fixture.decisions.watchlist.items(), before);
}

#[tokio::test]
async fn a_rejected_request_cannot_be_decided_again() {
    let fixture = auth_fixture();
    signed(fixture.server.post(&url("reject")), owner_cookie())
        .await
        .assert_status_ok();

    for decision in ["reject", "approve"] {
        let again = signed(fixture.server.post(&url(decision)), owner_cookie()).await;

        again.assert_status(StatusCode::CONFLICT);
    }
    assert_eq!(status(&fixture), ApprovalStatus::Rejected);
}

#[tokio::test]
async fn another_business_gets_404_and_cannot_reject_it() {
    let fixture = auth_fixture();

    let response = signed(fixture.server.post(&url("reject")), other_cookie()).await;

    response.assert_status(StatusCode::NOT_FOUND);
    assert_eq!(status(&fixture), ApprovalStatus::Pending);
}

#[tokio::test]
async fn a_failed_save_of_the_decision_is_503_and_still_pending() {
    let fixture = auth_fixture();
    fixture
        .decisions
        .approvals
        .fail_next_decide_with(StorageError::Unavailable);

    let response = signed(fixture.server.post(&url("reject")), owner_cookie()).await;

    response.assert_status(StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(status(&fixture), ApprovalStatus::Pending);
}
