use pandu_application::assistant::{ToolContext, ToolError, ToolOutput};
use pandu_domain::area::{FactorKey, Profile};
use pandu_testkit::FakeModel;
use pandu_testkit::assistant_world::assistant_world;
use serde_json::{Value, json};

async fn find(args: Value) -> Result<ToolOutput, ToolError> {
    let context = ToolContext {
        owner: None,
        profile: Profile::Coffee,
    };
    assistant_world(FakeModel::unconfigured())
        .tools()
        .run("find_areas", &context, &args)
        .await
}

#[tokio::test]
async fn returns_the_three_best_scores_by_default() {
    let found = find(json!({})).await.unwrap();

    let ranks: Vec<u8> = found.areas.iter().map(|area| area.rank).collect();
    assert_eq!(ranks, [1, 2, 3]);
    assert_eq!(found.data["jenis_usaha"], "kopi");
    assert_eq!(found.map.unwrap().mode.unwrap().as_str(), "kopi");
}

#[tokio::test]
async fn sorts_by_the_fewest_competitors() {
    let found = find(json!({"urut": "pesaing_sedikit", "jenis_usaha": "makan", "jumlah": 10}))
        .await
        .unwrap();

    let room: Vec<u8> = found
        .areas
        .iter()
        .map(|area| area.factor(FactorKey::Competition))
        .collect();
    assert_eq!(room.len(), 10);
    assert!(room.windows(2).all(|pair| pair[0] >= pair[1]));
}

#[tokio::test]
async fn sorts_by_density_on_the_density_map() {
    let found = find(json!({"urut": "kepadatan"})).await.unwrap();

    let densities: Vec<f64> = found.data["kecamatan"]
        .as_array()
        .unwrap()
        .iter()
        .map(|area| area["usaha_fnb_per_km2"].as_f64().unwrap())
        .collect();
    assert!(densities.windows(2).all(|pair| pair[0] >= pair[1]));
    assert_eq!(found.map.unwrap().mode.unwrap().as_str(), "kepadatan");
}

#[tokio::test]
async fn looks_up_named_areas_and_refuses_unknown_ones() {
    let found = find(json!({"kecamatan": ["coblong", "Lengkong"]}))
        .await
        .unwrap();
    let missing = find(json!({"kecamatan": ["Menteng"]})).await;
    let odd = find(json!({"urut": "acak"})).await;

    assert_eq!(found.detail, "2 kecamatan ditemukan");
    assert!(found.map.is_none());
    assert!(matches!(missing, Err(ToolError::InvalidArguments(_))));
    assert!(matches!(odd, Err(ToolError::InvalidArguments(_))));
}
