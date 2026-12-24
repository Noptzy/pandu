#[path = "common/areas.rs"]
mod areas;
#[path = "common/profile.rs"]
mod profile;

use areas::{area_facts, area_shapes};
use pandu_bootstrap::error::BootstrapError;
use pandu_bootstrap::seed_areas::parse_areas;
use pandu_bootstrap::seed_model::AreaSeed;
use serde_json::{Value, json};

fn parse(shapes: &Value, facts: &Value) -> Result<Vec<AreaSeed>, BootstrapError> {
    parse_areas(&shapes.to_string(), &facts.to_string())
}

fn assert_rejected(shapes: &Value, facts: &Value, fragments: &[&str]) {
    let text = parse(shapes, facts)
        .expect_err("seed is rejected")
        .to_string();
    for fragment in fragments {
        assert!(text.contains(fragment), "{fragment} not in {text}");
    }
}

fn facts_with(mutate: impl Fn(&mut Value)) -> Value {
    let mut facts = area_facts(30);
    mutate(&mut facts[3]);
    facts
}

#[test]
fn parses_thirty_areas_in_id_order() {
    let areas = parse(&area_shapes(30), &area_facts(30)).expect("valid seed");
    assert_eq!(areas.len(), 30);
    assert_eq!(areas[7].id, 7);
    assert_eq!(areas[7].name, "Area 7");
    assert_eq!(areas[7].population, 79226);
    assert_eq!(areas[7].count_cafe, 57);
    assert_eq!(areas[7].count_restaurant, 137);
    assert_eq!(areas[7].count_snack, 12);
    assert_eq!(areas[7].area_m2, 6_260_000);
    assert_eq!(areas[7].geometry["type"], "Polygon");
}

#[test]
fn orders_areas_given_out_of_order() {
    let mut shapes = area_shapes(30);
    let mut facts = area_facts(30);
    shapes["features"]
        .as_array_mut()
        .expect("features")
        .reverse();
    facts.as_array_mut().expect("facts").reverse();
    let areas = parse(&shapes, &facts).expect("valid seed");
    let ids: Vec<i16> = areas.iter().map(|area| area.id).collect();
    assert_eq!(ids, (0..30).collect::<Vec<i16>>());
}

#[test]
fn rejects_the_wrong_number_of_areas_naming_the_file() {
    let shapes_error = [&area_shapes(29), &area_shapes(0)];
    for shapes in shapes_error {
        assert_rejected(shapes, &area_facts(30), &["areas.geojson", "expected 30"]);
    }
    assert_rejected(
        &area_shapes(30),
        &area_facts(31),
        &["area-facts.json", "found 31"],
    );
    assert_rejected(&area_shapes(0), &area_facts(0), &["expected 30"]);
}

#[test]
fn rejects_a_duplicate_id() {
    let mut facts = area_facts(30);
    facts[5] = facts[4].clone();
    assert_rejected(&area_shapes(30), &facts, &["area id 4 appears twice"]);
}

#[test]
fn rejects_ids_outside_the_range() {
    for id in [30, -1] {
        let mut facts = area_facts(30);
        facts[29]["id"] = json!(id);
        let message = format!("area id {id} is outside");
        assert_rejected(&area_shapes(30), &facts, &[message.as_str()]);
    }
}

#[test]
fn rejects_names_that_differ_between_the_files() {
    let facts = facts_with(|record| record["name"] = json!("Lain"));
    assert_rejected(
        &area_shapes(30),
        &facts,
        &["area 3 (Lain)", "areas.geojson"],
    );
}

#[test]
fn rejects_a_blank_name() {
    let mut shapes = area_shapes(30);
    shapes["features"][3]["properties"]["name"] = json!(" ");
    let facts = facts_with(|record| record["name"] = json!(" "));
    assert_rejected(&shapes, &facts, &["name is blank"]);
}

#[test]
fn rejects_a_missing_field_naming_file_and_field() {
    let facts = facts_with(|record| {
        record.as_object_mut().expect("record").remove("population");
    });
    assert_rejected(&area_shapes(30), &facts, &["area-facts.json", "population"]);
}

#[test]
fn rejects_a_missing_count_naming_its_path() {
    let facts = facts_with(|record| {
        record["counts"]
            .as_object_mut()
            .expect("counts")
            .remove("restaurant");
    });
    assert_rejected(&area_shapes(30), &facts, &["counts", "restaurant"]);
}

#[test]
fn rejects_negative_population_and_counts_naming_the_field() {
    let population = facts_with(|record| record["population"] = json!(-5));
    assert_rejected(
        &area_shapes(30),
        &population,
        &["population must not be negative"],
    );
    let snack = facts_with(|record| record["counts"]["snack"] = json!(-1));
    assert_rejected(&area_shapes(30), &snack, &["counts.snack"]);
}

#[test]
fn stores_the_area_size_in_square_meters() {
    let facts = facts_with(|record| record["area_km2"] = json!(0.01));
    let areas = parse(&area_shapes(30), &facts).expect("valid seed");
    assert_eq!(areas[3].area_m2, 10_000);
}

#[test]
fn rejects_an_area_size_of_zero_or_less() {
    for size in [json!(0), json!(0.000_000_1), json!(-2.5)] {
        let facts = facts_with(|record| record["area_km2"] = size.clone());
        assert_rejected(&area_shapes(30), &facts, &["area_km2"]);
    }
}

#[test]
fn rejects_a_geometry_that_is_not_a_polygon() {
    let mut shapes = area_shapes(30);
    shapes["features"][3]["geometry"] = json!({ "type": "Point", "coordinates": [107.0, -6.0] });
    assert_rejected(&shapes, &area_facts(30), &["areas.geojson", "Polygon"]);
}

#[test]
fn rejects_malformed_json_naming_the_file() {
    let facts = area_facts(30).to_string();
    let shapes = area_shapes(30).to_string();
    let geometry_error = parse_areas("{\"features\": [", &facts).expect_err("rejected");
    assert!(geometry_error.to_string().contains("areas.geojson"));
    let facts_error = parse_areas(&shapes, "[{\"id\": 0,").expect_err("rejected");
    assert!(facts_error.to_string().contains("area-facts.json"));
}

#[test]
fn profile_problems_name_the_area_and_profile() {
    let facts = facts_with(|record| record["profiles"]["eatery"]["factors"]["G"] = json!(101));
    assert_rejected(&area_shapes(30), &facts, &["area 3", "eatery", "factors.G"]);
}
