use std::time::Duration;

use pandu_application::approval::{ActionExecutor, ActionFailure, ApproveApprovalUseCase};
use pandu_application::sales::PreviewImportUseCase;
use pandu_domain::approval::ActionSummary;
use pandu_domain::approval::{Actor, ApprovalAction, ApprovalStatus};
use pandu_domain::ports::{SheetError, SheetReader, SheetRow};
use pandu_testkit::decision_world::{approve_with, decision_ports, owner, seed_pending};
use pandu_testkit::kitchen_world::{KitchenPorts, kitchen_owner};
use pandu_testkit::{FakeActionExecutor, FakeUnit};
use tokio::time::timeout;
use uuid::Uuid;

const DEADLINE: Duration = Duration::from_millis(20);

#[derive(Clone)]
struct StuckExecutor;

impl ActionExecutor<FakeUnit> for StuckExecutor {
    async fn describe(
        &self,
        _business_id: Uuid,
        _action: &ApprovalAction,
    ) -> Result<ActionSummary, ActionFailure> {
        std::future::pending().await
    }

    async fn execute(
        &self,
        _unit: &mut FakeUnit,
        _actor: Actor,
        _action: &ApprovalAction,
    ) -> Result<(), ActionFailure> {
        std::future::pending().await
    }
}

#[derive(Clone)]
struct StuckReader;

impl SheetReader for StuckReader {
    async fn read(
        &self,
        _file_name: &str,
        _content_base64: &str,
    ) -> Result<Vec<SheetRow>, SheetError> {
        std::future::pending().await
    }
}

#[tokio::test]
async fn an_approval_cut_off_mid_action_stays_pending_and_can_be_approved_again() {
    let ports = decision_ports();
    let mine = owner(1);
    let id = seed_pending(&ports, &mine, 3);
    let stuck =
        ApproveApprovalUseCase::new(ports.approvals.clone(), StuckExecutor, ports.clock.clone());

    let cancelled = timeout(DEADLINE, stuck.execute(&mine, id)).await;

    assert!(cancelled.is_err());
    let stored = ports.approvals.get(id).unwrap();
    assert_eq!(stored.approval.status(), ApprovalStatus::Pending);

    let executor = FakeActionExecutor::default();
    let retried = approve_with(&ports, &executor).execute(&mine, id).await;

    assert_eq!(retried.unwrap().status, ApprovalStatus::Approved);
    assert_eq!(executor.committed().len(), 1);
}

#[tokio::test]
async fn a_file_that_is_still_being_read_at_the_deadline_leaves_no_preview() {
    let ports = KitchenPorts::default();
    let preview = PreviewImportUseCase::new(
        ports.store.clone(),
        ports.store.clone(),
        StuckReader,
        ports.previews.clone(),
        ports.clock.clone(),
    );

    let owner = kitchen_owner(1);
    let cancelled = timeout(DEADLINE, preview.execute(&owner, "a.csv", "x")).await;

    assert!(cancelled.is_err());
    assert!(ports.previews.preview_of(owner.business_id).is_none());
    assert_eq!(ports.store.stored_sales().len(), 0);
}
