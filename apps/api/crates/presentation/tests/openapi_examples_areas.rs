#[path = "common/fixture.rs"]
mod fixture;

use fixture::fixture;
use serde_json::Value;

async fn json(url: &str) -> Value {
    let response = fixture(true).0.get(url).await;
    response.assert_status_ok();
    response.json::<Value>()
}

fn keys(value: &Value) -> Vec<String> {
    let mut found: Vec<String> = value.as_object().unwrap().keys().cloned().collect();
    found.sort();
    found
}

fn example(document: &Value, path: &str, media: &str) -> Value {
    document["paths"][path]["get"]["responses"]["200"]["content"][media]["example"].clone()
}

#[tokio::test]
async fn the_area_examples_have_the_shape_of_the_live_answers() {
    let document = json("/api/openapi.json").await;

    let list = json("/api/areas?profile=coffee").await;
    let detail = json("/api/areas/15?profile=coffee").await;
    let comparison = json("/api/areas/compare?ids=1,2&profile=coffee").await;

    let listed = example(&document, "/areas", "application/json");
    assert_eq!(keys(&listed["data"][0]), keys(&list["data"][0]));
    let shown = example(&document, "/areas/{id}", "application/json");
    assert_eq!(keys(&shown["data"]), keys(&detail["data"]));
    let compared = example(&document, "/areas/compare", "application/json");
    assert_eq!(keys(&compared["data"]), keys(&comparison["data"]));
}

#[tokio::test]
async fn the_map_examples_have_the_shape_of_the_live_documents() {
    let document = json("/api/openapi.json").await;

    for path in ["/map/points", "/map/areas"] {
        let live = json(&format!("/api{path}")).await;
        let shown = example(&document, path, "application/geo+json");

        assert_eq!(keys(&shown), keys(&live), "{path}");
        assert_eq!(
            keys(&shown["features"][0]),
            keys(&live["features"][0]),
            "{path}"
        );
        assert_eq!(
            keys(&shown["features"][0]["properties"]),
            keys(&live["features"][0]["properties"]),
            "{path}"
        );
    }
}
