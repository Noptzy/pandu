use serde_json::{Value, json};

pub fn points() -> Value {
    json!({
        "type": "FeatureCollection",
        "features": [
            {
                "type": "Feature",
                "geometry": { "type": "Point", "coordinates": [107.58116, -6.88694] },
                "properties": { "layer": "fnb", "kind": "restaurant", "name": "Terazza" }
            },
            {
                "type": "Feature",
                "geometry": { "type": "Point", "coordinates": [107.61453, -6.91474] },
                "properties": { "layer": "crowd_puller", "kind": "school", "name": "SMPN 5" }
            }
        ]
    })
}

pub fn areas() -> Value {
    json!({
        "type": "FeatureCollection",
        "features": [{
            "type": "Feature",
            "id": 15,
            "geometry": {
                "type": "Polygon",
                "coordinates": [[
                    [107.64188, -6.94545], [107.65298, -6.94186], [107.65276, -6.94089], [107.64188, -6.94545]
                ]]
            },
            "properties": { "id": 15, "name": "Kiaracondong" }
        }]
    })
}
