use pandu_domain::area::{CrowdPullerKind, FnbCategory, MapPoints};
use pandu_presentation::map::dto::PointFeatureCollection;
use pandu_testkit::{crowd_puller, fnb_point, sample_map_points};
use serde_json::{Value, json};

fn to_json(points: &MapPoints) -> Value {
    serde_json::to_value(PointFeatureCollection::from(points)).expect("serializes")
}

#[test]
fn food_points_come_first_then_crowd_pullers_each_in_stored_order() {
    let document = to_json(&sample_map_points());

    let names: Vec<&str> = document["features"]
        .as_array()
        .unwrap()
        .iter()
        .map(|feature| feature["properties"]["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        names,
        [
            "Kopi Satu",
            "Warung Dua",
            "Jajan Tiga",
            "Kampus Satu",
            "Mal Dua"
        ]
    );
}

#[test]
fn every_category_and_kind_has_a_distinct_snake_case_name() {
    let points = MapPoints {
        fnb_points: FnbCategory::ALL
            .into_iter()
            .map(|category| fnb_point(category, "a", 1))
            .collect(),
        crowd_pullers: CrowdPullerKind::ALL
            .into_iter()
            .map(|kind| crowd_puller(kind, "b", 1))
            .collect(),
    };

    let document = to_json(&points);

    let kinds: Vec<&str> = document["features"]
        .as_array()
        .unwrap()
        .iter()
        .map(|feature| feature["properties"]["kind"].as_str().unwrap())
        .collect();
    assert_eq!(
        kinds,
        [
            "cafe",
            "restaurant",
            "snack",
            "campus",
            "office",
            "mall",
            "school"
        ]
    );
}

#[test]
fn coordinates_are_longitude_then_latitude() {
    let mut point = fnb_point(FnbCategory::Cafe, "a", 1);
    point.lon = 107.5;
    point.lat = -6.5;
    let document = to_json(&MapPoints {
        fnb_points: vec![point],
        crowd_pullers: vec![],
    });

    assert_eq!(
        document["features"][0]["geometry"],
        json!({ "type": "Point", "coordinates": [107.5, -6.5] })
    );
}

#[test]
fn no_points_gives_an_empty_collection_with_its_type() {
    let document = to_json(&MapPoints {
        fnb_points: vec![],
        crowd_pullers: vec![],
    });

    assert_eq!(
        document,
        json!({ "type": "FeatureCollection", "features": [] })
    );
}

#[test]
fn the_layer_tells_food_points_from_pullers() {
    let document = to_json(&sample_map_points());

    let layers: Vec<&str> = document["features"]
        .as_array()
        .unwrap()
        .iter()
        .map(|feature| feature["properties"]["layer"].as_str().unwrap())
        .collect();
    assert_eq!(
        layers,
        ["fnb", "fnb", "fnb", "crowd_puller", "crowd_puller"]
    );
}

#[test]
fn the_same_input_always_serializes_to_the_same_text() {
    let points = sample_map_points();

    assert_eq!(
        serde_json::to_string(&PointFeatureCollection::from(&points)).unwrap(),
        serde_json::to_string(&PointFeatureCollection::from(&points)).unwrap()
    );
}
