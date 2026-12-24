use pandu_application::assistant::{ToolContext, ToolError, ToolOutput};
use pandu_domain::area::Profile;
use pandu_testkit::FakeModel;
use pandu_testkit::assistant_world::assistant_world;
use serde_json::{Value, json};

async fn compare(args: Value) -> Result<ToolOutput, ToolError> {
    let context = ToolContext {
        owner: None,
        profile: Profile::Coffee,
    };
    assistant_world(FakeModel::unconfigured())
        .tools()
        .run("compare_areas", &context, &args)
        .await
}

#[tokio::test]
async fn names_a_winner_and_marks_the_areas_on_the_map() {
    let compared = compare(json!({"kecamatan": ["Coblong", "Lengkong", "Sukajadi"]}))
        .await
        .unwrap();

    let best = compared.areas.iter().map(|area| area.score).max().unwrap();
    let winner = compared
        .areas
        .iter()
        .find(|area| compared.data["pemenang"] == area.name.as_str())
        .unwrap();
    assert_eq!(winner.score, best);
    assert_eq!(compared.detail, "Tertinggi Coblong, 54");
    assert_eq!(compared.map.unwrap().compare.len(), 3);
}

#[tokio::test]
async fn needs_two_to_three_different_areas() {
    for names in [
        json!(["Coblong"]),
        json!(["Coblong", "coblong"]),
        json!(["Coblong", "Lengkong", "Sukajadi", "Andir"]),
    ] {
        let refused = compare(json!({ "kecamatan": names })).await;

        assert!(
            matches!(refused, Err(ToolError::InvalidArguments(_))),
            "{names}"
        );
    }
}
