#[path = "common/points.rs"]
mod points;

use pandu_bootstrap::error::BootstrapError;
use pandu_bootstrap::seed_model::PointSeed;
use pandu_bootstrap::seed_points::{parse_crowd_pullers, parse_fnb_points};
use serde_json::{Value, json};

fn fnb(value: &Value) -> Result<Vec<PointSeed>, BootstrapError> {
    parse_fnb_points(&value.to_string())
}

fn fnb_rejection(value: &Value) -> String {
    fnb(value).expect_err("points are rejected").to_string()
}

#[test]
fn parses_the_expected_number_of_fnb_points() {
    let parsed = fnb(&points::points(5775, "category", "restaurant")).expect("valid points");
    assert_eq!(parsed.len(), 5775);
    assert_eq!(parsed[1].name, "Titik 1");
    assert!((parsed[1].lat + 6.9).abs() < f64::EPSILON);
}

#[test]
fn rejects_one_point_too_few() {
    let text = fnb_rejection(&points::points(5774, "category", "cafe"));
    assert!(
        text.contains("fnb-points.geojson") && text.contains("expected 5775"),
        "{text}"
    );
}

#[test]
fn rejects_one_point_too_many() {
    let text = fnb_rejection(&points::points(5776, "category", "cafe"));
    assert!(text.contains("found 5776"), "{text}");
}

#[test]
fn rejects_an_empty_collection() {
    let text = fnb_rejection(&points::points(0, "category", "cafe"));
    assert!(text.contains("expected 5775"), "{text}");
}

#[test]
fn rejects_an_unknown_category() {
    let mut collection = points::points(5775, "category", "cafe");
    collection["features"][10]["properties"]["category"] = json!("bar");
    let text = fnb_rejection(&collection);
    assert!(
        text.contains("features[10]") && text.contains("bar"),
        "{text}"
    );
}

#[test]
fn accepts_an_empty_name() {
    let mut collection = points::points(5775, "category", "cafe");
    collection["features"][2]["properties"]["name"] = json!("");
    assert_eq!(fnb(&collection).expect("empty name is allowed")[2].name, "");
}

#[test]
fn rejects_a_missing_name_naming_the_field() {
    let mut collection = points::points(5775, "category", "cafe");
    collection["features"][2]["properties"]
        .as_object_mut()
        .expect("properties")
        .remove("name");
    let text = fnb_rejection(&collection);
    assert!(
        text.contains("features[2].properties") && text.contains("name"),
        "{text}"
    );
}

#[test]
fn rejects_a_missing_geometry() {
    let mut collection = points::points(5775, "category", "cafe");
    collection["features"][0]
        .as_object_mut()
        .expect("feature")
        .remove("geometry");
    assert!(fnb_rejection(&collection).contains("geometry"));
}

#[test]
fn rejects_coordinates_with_three_values() {
    let mut collection = points::points(5775, "category", "cafe");
    collection["features"][0]["geometry"]["coordinates"] = json!([107.0, -6.9, 700.0]);
    assert!(fnb_rejection(&collection).contains("coordinates"));
}

#[test]
fn rejects_a_longitude_out_of_range() {
    let mut collection = points::points(5775, "category", "cafe");
    collection["features"][4]["geometry"]["coordinates"] = json!([181.0, -6.9]);
    let text = fnb_rejection(&collection);
    assert!(
        text.contains("features[4]") && text.contains("outside the valid range"),
        "{text}"
    );
}

#[test]
fn rejects_a_latitude_out_of_range() {
    let mut collection = points::points(5775, "category", "cafe");
    collection["features"][4]["geometry"]["coordinates"] = json!([107.0, -90.5]);
    assert!(fnb_rejection(&collection).contains("outside the valid range"));
}

#[test]
fn rejects_coordinates_that_are_not_numbers() {
    let mut collection = points::points(5775, "category", "cafe");
    collection["features"][4]["geometry"]["coordinates"] = json!(["timur", "selatan"]);
    assert!(fnb_rejection(&collection).contains("features[4].geometry.coordinates"));
}

#[test]
fn rejects_an_exact_duplicate_point() {
    let mut collection = points::points(5775, "category", "cafe");
    collection["features"][9] = collection["features"][8].clone();
    let text = fnb_rejection(&collection);
    assert!(
        text.contains("features[9]") && text.contains("duplicate"),
        "{text}"
    );
}

#[test]
fn accepts_the_same_place_with_another_category() {
    let mut collection = points::points(5775, "category", "cafe");
    collection["features"][9] = collection["features"][8].clone();
    collection["features"][9]["properties"]["category"] = json!("snack");
    assert!(fnb(&collection).is_ok());
}

#[test]
fn the_food_file_requires_the_category_property() {
    let text = fnb_rejection(&points::points(5775, "kind", "cafe"));
    assert!(text.contains("category"), "{text}");
}

#[test]
fn parses_the_expected_number_of_crowd_pullers() {
    let parsed = parse_crowd_pullers(&points::points(2161, "kind", "campus").to_string())
        .expect("valid pullers");
    assert_eq!(parsed.len(), 2161);
}

#[test]
fn the_puller_file_requires_the_kind_property() {
    let error = parse_crowd_pullers(&points::points(2161, "category", "campus").to_string())
        .expect_err("rejected");
    assert!(error.to_string().contains("kind"), "{error}");
}

#[test]
fn rejects_an_unknown_puller_kind() {
    let mut collection = points::points(2161, "kind", "campus");
    collection["features"][3]["properties"]["kind"] = json!("park");
    let error = parse_crowd_pullers(&collection.to_string()).expect_err("rejected");
    let text = error.to_string();
    assert!(
        text.contains("crowd-pullers.geojson") && text.contains("park"),
        "{text}"
    );
}

#[test]
fn rejects_malformed_puller_json() {
    let error = parse_crowd_pullers("not json").expect_err("rejected");
    assert!(error.to_string().contains("crowd-pullers.geojson"));
}
