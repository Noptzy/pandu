use pandu_application::assistant::{ToolContext, ToolError, ToolOutput};
use pandu_domain::area::Profile;
use pandu_testkit::FakeModel;
use pandu_testkit::assistant_world::assistant_world;
use serde_json::{Value, json};

async fn explain(args: Value) -> Result<ToolOutput, ToolError> {
    let context = ToolContext {
        owner: None,
        profile: Profile::Coffee,
    };
    assistant_world(FakeModel::unconfigured())
        .tools()
        .run("explain_area", &context, &args)
        .await
}

#[tokio::test]
async fn gives_rank_reasons_and_risks_and_selects_the_area() {
    let explained = explain(json!({"kecamatan": "Coblong"})).await.unwrap();

    let area = &explained.areas[0];
    assert_eq!(
        explained.detail,
        format!("{} dari 100, peringkat {} dari 30", area.score, area.rank)
    );
    assert!(explained.data["alasan"].is_array());
    assert!(explained.data["risiko"].is_array());
    assert_eq!(explained.map.unwrap().select, Some(area.id));
}

#[tokio::test]
async fn explains_exactly_one_known_area() {
    for args in [
        json!({}),
        json!({"kecamatan": "Menteng"}),
        json!({"kecamatan": ["Coblong", "Andir"]}),
    ] {
        assert!(matches!(
            explain(args).await,
            Err(ToolError::InvalidArguments(_))
        ));
    }
}
