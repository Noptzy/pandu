use chrono::NaiveDate;
#[path = "common/signed.rs"]
mod signed;

use axum::http::StatusCode;
use pandu_domain::StorageError;
use pandu_domain::approval::{ApprovalAction, ApprovalStatus, ProductionLine};
use pandu_domain::watchlist::SavedBy;
use pandu_testkit::auth_server::{AuthFixture, auth_fixture, other_cookie, owner_cookie};
use pandu_testkit::decision_seed::SEEDED_APPROVAL_ID;
use pandu_testkit::decision_world::pending_record;
use serde_json::Value;
use signed::signed;
use uuid::Uuid;

fn url(id: impl std::fmt::Display) -> String {
    format!("/api/approvals/{id}/approve")
}

fn status_of(fixture: &AuthFixture, id: Uuid) -> ApprovalStatus {
    fixture
        .decisions
        .approvals
        .get(id)
        .unwrap()
        .approval
        .status()
}

fn saved_by_assistant(fixture: &AuthFixture) -> usize {
    fixture
        .decisions
        .watchlist
        .items()
        .iter()
        .filter(|item| item.saved_by == SavedBy::Assistant)
        .count()
}

#[tokio::test]
async fn approving_runs_the_action_and_answers_with_who_decided() {
    let fixture = auth_fixture();

    let response = signed(
        fixture.server.post(&url(SEEDED_APPROVAL_ID)),
        owner_cookie(),
    )
    .await;

    response.assert_status_ok();
    let record = response.json::<Value>()["data"].clone();
    assert_eq!(record["status"], "approved");
    assert_eq!(record["decidedByName"], "Rani Lestari");
    assert!(record["decidedAt"].is_string());
    assert_eq!(saved_by_assistant(&fixture), 1);
}

#[tokio::test]
async fn two_approvals_at_once_run_the_action_once_and_the_loser_gets_409() {
    let fixture = auth_fixture();
    let target = url(SEEDED_APPROVAL_ID);

    let (first, second) = tokio::join!(
        signed(fixture.server.post(&target), owner_cookie()),
        signed(fixture.server.post(&target), owner_cookie()),
    );

    let mut statuses = [first.status_code(), second.status_code()];
    statuses.sort();
    assert_eq!(statuses, [StatusCode::OK, StatusCode::CONFLICT]);
    assert_eq!(saved_by_assistant(&fixture), 1);
}

#[tokio::test]
async fn a_decided_request_answers_409() {
    let fixture = auth_fixture();
    let target = url(SEEDED_APPROVAL_ID);
    signed(fixture.server.post(&target), owner_cookie())
        .await
        .assert_status_ok();

    let again = signed(fixture.server.post(&target), owner_cookie()).await;

    again.assert_status(StatusCode::CONFLICT);
    let problem = again.json::<Value>();
    assert_eq!(problem["errors"][0]["code"], "ALREADY_DECIDED");
    assert_eq!(saved_by_assistant(&fixture), 1);
}

#[tokio::test]
async fn another_business_gets_404_and_the_request_stays_pending() {
    let fixture = auth_fixture();

    let response = signed(
        fixture.server.post(&url(SEEDED_APPROVAL_ID)),
        other_cookie(),
    )
    .await;

    response.assert_status(StatusCode::NOT_FOUND);
    assert_eq!(
        status_of(&fixture, SEEDED_APPROVAL_ID),
        ApprovalStatus::Pending
    );
    assert_eq!(saved_by_assistant(&fixture), 0);
}

#[tokio::test]
async fn an_unknown_or_malformed_id_is_a_404() {
    let fixture = auth_fixture();

    for id in [Uuid::from_u128(9).to_string(), "bukan-uuid".to_owned()] {
        let response = signed(fixture.server.post(&url(&id)), owner_cookie()).await;

        response.assert_status(StatusCode::NOT_FOUND);
        assert_eq!(response.json::<Value>()["code"], "NOT_FOUND", "{id}");
    }
}

#[tokio::test]
async fn a_plan_whose_menu_is_gone_is_409_and_stays_pending() {
    let fixture = auth_fixture();
    let id = Uuid::from_u128(77);
    let action = ApprovalAction::SaveProductionPlan {
        plan_date: NaiveDate::from_ymd_opt(2026, 12, 19).expect("valid date"),
        lines: vec![ProductionLine {
            menu_item_id: Uuid::from_u128(1),
            quantity: 3,
        }],
    };
    let business = fixture.owner.business.id();
    fixture
        .decisions
        .approvals
        .seed(pending_record(&fixture.decisions, id, business, action));

    let response = signed(fixture.server.post(&url(id)), owner_cookie()).await;

    response.assert_status(StatusCode::CONFLICT);
    let problem = response.json::<Value>();
    assert_eq!(problem["errors"][0]["code"], "PLAN_MENU_GONE");
    assert_eq!(status_of(&fixture, id), ApprovalStatus::Pending);
}

#[tokio::test]
async fn a_failed_write_leaves_it_pending_and_it_can_be_approved_again() {
    let fixture = auth_fixture();
    let target = url(SEEDED_APPROVAL_ID);
    fixture
        .decisions
        .watchlist
        .fail_next_with(StorageError::Unavailable);

    let failed = signed(fixture.server.post(&target), owner_cookie()).await;

    failed.assert_status(StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(
        status_of(&fixture, SEEDED_APPROVAL_ID),
        ApprovalStatus::Pending
    );
    assert_eq!(saved_by_assistant(&fixture), 0);

    let retried = signed(fixture.server.post(&target), owner_cookie()).await;

    retried.assert_status_ok();
    assert_eq!(saved_by_assistant(&fixture), 1);
}
