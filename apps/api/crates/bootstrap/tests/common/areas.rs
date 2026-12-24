use serde_json::{Value, json};

use super::profile::profile_facts;

pub fn area_shapes(count: u32) -> Value {
    let features: Vec<Value> = (0..count)
        .map(|id| {
            json!({
                "type": "Feature",
                "properties": { "id": id, "name": format!("Area {id}") },
                "geometry": {
                    "type": "Polygon",
                    "coordinates": [[[107.0, -6.0], [107.1, -6.0], [107.1, -6.1], [107.0, -6.0]]]
                }
            })
        })
        .collect();
    json!({ "type": "FeatureCollection", "features": features })
}

fn area_fact(id: u32) -> Value {
    json!({
        "id": id,
        "name": format!("Area {id}"),
        "population": 79226,
        "area_km2": 6.26,
        "counts": { "cafe": 57, "restaurant": 137, "snack": 12 },
        "profiles": { "coffee": profile_facts(), "eatery": profile_facts() }
    })
}

pub fn area_facts(count: u32) -> Value {
    Value::Array((0..count).map(area_fact).collect())
}
