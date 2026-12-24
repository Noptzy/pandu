use pandu_application::assistant::{ToolContext, ToolError, ToolRegistry};
use pandu_domain::area::Profile;
use pandu_testkit::FakeModel;
use pandu_testkit::assistant_world::assistant_world;
use serde_json::json;

const VISITOR: ToolContext = ToolContext {
    owner: None,
    profile: Profile::Coffee,
};

#[tokio::test]
async fn a_visitor_cannot_run_the_write_tool_even_by_name() {
    let world = assistant_world(FakeModel::unconfigured());

    let refused = world
        .tools()
        .run(
            "save_watchlist",
            &VISITOR,
            &json!({"kecamatan": ["Coblong"]}),
        )
        .await;

    assert_eq!(refused, Err(ToolError::NotAllowed));
    assert_eq!(
        world.ports.approvals.all(),
        [] as [pandu_domain::approval::ApprovalRecord; 0]
    );
}

#[tokio::test]
async fn unknown_tools_are_reported_and_still_get_a_step_title() {
    let registry = assistant_world(FakeModel::unconfigured()).tools();

    let unknown = registry
        .run("delete_everything", &VISITOR, &json!({}))
        .await;

    assert_eq!(unknown, Err(ToolError::UnknownTool));
    assert_eq!(
        registry.title("delete_everything", &json!({})),
        "Menjalankan langkah"
    );
    assert_eq!(
        registry.title("explain_area", &json!({"kecamatan": "Coblong"})),
        "Mengambil skor Coblong"
    );
}

#[test]
fn an_empty_registry_declares_nothing() {
    assert_eq!(
        ToolRegistry::default().declarations(&VISITOR),
        [] as [pandu_application::assistant::ToolDeclaration; 0]
    );
}
