use pandu_domain::area::{AreaGeometry, AreaShape};
use pandu_presentation::map::dto::AreaFeatureCollection;
use pandu_testkit::{square_shape, thirty_square_shapes};
use serde_json::{Value, json};

fn to_json(shapes: &[AreaShape]) -> Value {
    serde_json::to_value(AreaFeatureCollection::from(shapes)).expect("serializes")
}

#[test]
fn each_shape_becomes_one_feature_with_a_top_level_id_and_properties() {
    let document = to_json(&[square_shape(4, "Kiaracondong")]);

    let feature = &document["features"][0];
    assert_eq!(feature["type"], "Feature");
    assert_eq!(feature["id"], 4);
    assert_eq!(
        feature["properties"],
        json!({ "id": 4, "name": "Kiaracondong" })
    );
}

#[test]
fn a_polygon_keeps_every_ring_including_holes() {
    let AreaGeometry::Polygon(mut rings) = square_shape(1, "x").geometry else {
        panic!("polygon");
    };
    rings.push(rings[0].clone());
    let shape = AreaShape {
        id: 1,
        name: "Berlubang".to_owned(),
        geometry: AreaGeometry::Polygon(rings),
    };

    let document = to_json(&[shape]);

    let geometry = &document["features"][0]["geometry"];
    assert_eq!(geometry["type"], "Polygon");
    assert_eq!(geometry["coordinates"].as_array().unwrap().len(), 2);
}

#[test]
fn a_multipolygon_nests_one_level_deeper() {
    let AreaGeometry::Polygon(rings) = square_shape(1, "x").geometry else {
        panic!("polygon");
    };
    let shape = AreaShape {
        id: 1,
        name: "Dua bagian".to_owned(),
        geometry: AreaGeometry::MultiPolygon(vec![rings.clone(), rings]),
    };

    let document = to_json(&[shape]);

    let coordinates = &document["features"][0]["geometry"]["coordinates"];
    assert_eq!(document["features"][0]["geometry"]["type"], "MultiPolygon");
    assert_eq!(coordinates[1][0][0].as_array().unwrap().len(), 2);
}

#[test]
fn thirty_shapes_keep_their_order() {
    let document = to_json(&thirty_square_shapes());

    let ids: Vec<u64> = document["features"]
        .as_array()
        .unwrap()
        .iter()
        .map(|feature| feature["id"].as_u64().unwrap())
        .collect();
    assert_eq!(ids, (1..=30).collect::<Vec<u64>>());
}

#[test]
fn no_shapes_gives_an_empty_collection() {
    assert_eq!(
        to_json(&[]),
        json!({ "type": "FeatureCollection", "features": [] })
    );
}

#[test]
fn names_with_quotes_and_emoji_survive() {
    let document = to_json(&[square_shape(2, "Kec. \"Ajaib\" 🚀")]);

    assert_eq!(
        document["features"][0]["properties"]["name"],
        "Kec. \"Ajaib\" 🚀"
    );
}
