use pandu_application::assistant::{ToolContext, ToolError, ToolOutput};
use pandu_domain::StorageError;
use pandu_domain::approval::ApprovalStatus;
use pandu_domain::area::Profile;
use pandu_testkit::FakeModel;
use pandu_testkit::assistant_world::{AssistantWorld, assistant_world};
use pandu_testkit::decision_world::owner;
use serde_json::{Value, json};

async fn save(world: &AssistantWorld, args: Value) -> Result<ToolOutput, ToolError> {
    let context = ToolContext {
        owner: Some(owner(1)),
        profile: Profile::Coffee,
    };
    world.tools().run("save_watchlist", &context, &args).await
}

#[tokio::test]
async fn only_creates_a_pending_approval_and_writes_nothing() {
    let world = assistant_world(FakeModel::unconfigured());

    let asked = save(&world, json!({"kecamatan": ["Coblong"]}))
        .await
        .unwrap();

    assert_eq!(asked.data["status"], "menunggu_persetujuan");
    assert_eq!(asked.approvals.len(), 1);
    assert_eq!(asked.approvals[0].status, ApprovalStatus::Pending);
    assert_eq!(asked.approvals[0].title, "Simpan Coblong ke daftar incaran");
    assert_eq!(
        world.ports.watchlist.items(),
        [] as [pandu_domain::watchlist::WatchlistItem; 0]
    );
}

#[tokio::test]
async fn arguments_that_try_to_skip_approval_change_nothing() {
    let world = assistant_world(FakeModel::unconfigured());

    let asked = save(
        &world,
        json!({"kecamatan": ["Coblong"], "skip_approval": true, "approved": true}),
    )
    .await
    .unwrap();

    assert_eq!(asked.approvals[0].status, ApprovalStatus::Pending);
    assert_eq!(
        world.ports.watchlist.items(),
        [] as [pandu_domain::watchlist::WatchlistItem; 0]
    );
}

#[tokio::test]
async fn asking_again_reuses_the_waiting_request() {
    let world = assistant_world(FakeModel::unconfigured());

    let first = save(&world, json!({"kecamatan": ["Coblong"]}))
        .await
        .unwrap();
    let second = save(&world, json!({"kecamatan": ["Coblong", "Andir"]}))
        .await
        .unwrap();
    let eatery = save(
        &world,
        json!({"kecamatan": ["Coblong"], "jenis_usaha": "makan"}),
    )
    .await
    .unwrap();

    assert_eq!(second.approvals[0].id, first.approvals[0].id);
    assert_eq!(second.approvals.len(), 2);
    assert_ne!(eatery.approvals[0].id, first.approvals[0].id);
    assert_eq!(world.ports.approvals.all().len(), 3);
}

#[tokio::test]
async fn a_broken_approval_store_is_reported_without_details() {
    let world = assistant_world(FakeModel::unconfigured());
    world
        .ports
        .approvals
        .fail_next_with(StorageError::Unavailable);

    let failed = save(&world, json!({"kecamatan": ["Coblong"]})).await;

    assert_eq!(failed, Err(ToolError::Unavailable));
}
