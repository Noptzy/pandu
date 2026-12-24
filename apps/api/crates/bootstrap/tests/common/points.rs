use serde_json::{Value, json};

pub fn points(count: u32, property: &str, label: &str) -> Value {
    let features: Vec<Value> = (0..count)
        .map(|index| {
            let longitude = 107.0 + f64::from(index) * 0.0001;
            json!({
                "type": "Feature",
                "properties": { property: label, "name": format!("Titik {index}") },
                "geometry": { "type": "Point", "coordinates": [longitude, -6.9] }
            })
        })
        .collect();
    json!({ "type": "FeatureCollection", "features": features })
}
