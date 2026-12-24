#[path = "common/fixture.rs"]
mod fixture;

use fixture::fixture;
use serde_json::Value;

fn keys(value: &Value) -> Vec<&str> {
    let mut found: Vec<&str> = value
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    found.sort_unstable();
    found
}

async fn examples_and_live_row() -> (Vec<Value>, Value) {
    let server = fixture(true).0;
    let document = server.get("/api/openapi.json").await.json::<Value>();
    let example = &document["paths"]["/areas"]["get"]["responses"]["200"]["content"]["application/json"]
        ["example"]["data"];
    let live = server
        .get("/api/areas?profile=coffee")
        .await
        .json::<Value>();
    (example.as_array().unwrap().clone(), live["data"][0].clone())
}

#[tokio::test]
async fn every_example_row_has_exactly_the_members_of_a_live_row() {
    let (rows, live) = examples_and_live_row().await;

    assert_eq!(rows.len(), 4);
    for row in &rows {
        assert_eq!(keys(row), keys(&live), "{}", row["name"]);
        assert_eq!(keys(&row["counts"]), keys(&live["counts"]));
    }
}

#[tokio::test]
async fn every_example_total_and_density_follow_from_its_counts_and_area() {
    let (rows, _) = examples_and_live_row().await;

    for row in &rows {
        let counts = &row["counts"];
        let total: u64 = ["cafe", "restaurant", "snack"]
            .iter()
            .map(|key| counts[key].as_u64().unwrap())
            .sum();
        assert_eq!(counts["total"].as_u64(), Some(total), "{}", row["name"]);
        let density = f64::from(u32::try_from(total).unwrap()) / row["areaKm2"].as_f64().unwrap();
        let shown = row["densityPerKm2"].as_f64().unwrap();
        assert!((density - shown).abs() <= 1.0, "{}", row["name"]);
    }
}
