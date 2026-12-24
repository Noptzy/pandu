use pandu_application::assistant::ToolError;
use pandu_domain::StorageError;
use pandu_domain::area::Profile;
use pandu_testkit::FakeModel;
use pandu_testkit::assistant_world::assistant_world;

#[tokio::test]
async fn reuses_the_area_use_cases_for_board_detail_and_comparison() {
    let queries = assistant_world(FakeModel::unconfigured()).queries();

    let board = queries.board(Profile::Coffee).await.unwrap();
    let ids = [board[0].id, board[1].id];
    let detail = queries.detail(ids[0], Profile::Coffee).await.unwrap();
    let comparison = queries.compare(&ids, Profile::Coffee).await.unwrap();

    assert_eq!(board.len(), 30);
    assert_eq!(detail.summary.name, board[0].name);
    assert_eq!(comparison.areas.len(), 2);
}

#[tokio::test]
async fn unknown_areas_and_broken_storage_become_tool_errors() {
    let world = assistant_world(FakeModel::unconfigured());
    let queries = world.queries();

    let unknown = queries.detail(99, Profile::Coffee).await;
    let lonely = queries.compare(&[1], Profile::Coffee).await;
    world.ports.areas.fail_next_with(StorageError::Unavailable);
    let broken = queries.board(Profile::Eatery).await;

    assert!(matches!(unknown, Err(ToolError::InvalidArguments(_))));
    assert!(matches!(lonely, Err(ToolError::InvalidArguments(_))));
    assert_eq!(broken.err(), Some(ToolError::Unavailable));
}
