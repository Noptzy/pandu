use pandu_application::assistant::{ToolContext, ToolError, ToolOutput};
use pandu_domain::area::{FactorKey, Profile};
use pandu_testkit::assistant_world::assistant_world;
use pandu_testkit::{FakeModel, golden_scores};
use serde_json::{Value, json};

async fn score(args: Value) -> Result<ToolOutput, ToolError> {
    let context = ToolContext {
        owner: None,
        profile: Profile::Coffee,
    };
    assistant_world(FakeModel::unconfigured())
        .tools()
        .run("score_areas", &context, &args)
        .await
}

#[tokio::test]
async fn the_scores_are_the_ones_computed_by_code() {
    let scored = score(json!({"kecamatan": ["Coblong", "Lengkong"]}))
        .await
        .unwrap();

    let golden = golden_scores(Profile::Coffee);
    for area in &scored.areas {
        let expected = golden.iter().find(|row| row.id == area.id).unwrap();
        assert_eq!((area.score, area.rank), (expected.score, expected.rank));
    }
    assert_eq!(scored.detail, "6 faktor, bobot bawaan");
}

#[tokio::test]
async fn fractional_weights_are_normalised_and_change_the_score() {
    let scored = score(json!({"kecamatan": ["Coblong"], "bobot": {"permintaan": 0.5}}))
        .await
        .unwrap();

    let area = &scored.areas[0];
    assert_eq!(scored.data["bobot_total_100"]["permintaan"], 100);
    assert_eq!(scored.data["bobot_total_100"]["akses"], 0);
    assert_eq!(area.score, area.factor(FactorKey::Demand));
}

#[tokio::test]
async fn missing_names_and_broken_weights_are_refused() {
    let nameless = score(json!({})).await;
    let weightless = score(json!({"kecamatan": ["Coblong"], "bobot": {}})).await;

    assert!(matches!(nameless, Err(ToolError::InvalidArguments(_))));
    assert!(matches!(weightless, Err(ToolError::InvalidArguments(_))));
}
