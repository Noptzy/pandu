use pandu_application::area::AreaDetail;
use pandu_application::area::scoring::score_areas;
use pandu_domain::area::{Profile, ProfileWeights, ScoredArea};
use pandu_presentation::area::dto::AreaDetailResponse;
use pandu_testkit::{area_record, thirty_area_records};
use serde_json::Value;

fn detail_of(area: &ScoredArea) -> AreaDetail {
    AreaDetail::new(area, &ProfileWeights::default_for(Profile::Coffee))
}

fn sized(scaled: u64) -> Value {
    let mut record = area_record(1, "Alfa", [500_000; 6]);
    record.area_km2_scaled = scaled;
    let board = score_areas(Profile::Coffee, vec![record]).expect("valid record");
    serde_json::to_value(AreaDetailResponse::from(&detail_of(&board[0]))).expect("serializes")
}

#[test]
fn the_summary_members_sit_at_the_top_level_next_to_the_detail_members() {
    let board = score_areas(Profile::Coffee, thirty_area_records()).expect("valid records");

    let value = serde_json::to_value(AreaDetailResponse::from(&detail_of(&board[0]))).unwrap();

    let keys: Vec<&str> = value
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    for expected in [
        "id",
        "name",
        "score",
        "rank",
        "scoreClass",
        "verdict",
        "verdictLabel",
        "densityPerKm2",
        "densityRank",
        "population",
        "areaKm2",
        "counts",
        "confidence",
        "factors",
        "competitors",
        "competitorsCertain",
        "potentialCustomers",
        "reasons",
        "risks",
    ] {
        assert!(keys.contains(&expected), "{expected}");
    }
    assert_eq!(keys.len(), 19);
    assert!(value.get("summary").is_none());
}

#[test]
fn the_area_in_square_kilometres_is_the_scaled_value_over_a_million() {
    for (scaled, km2) in [
        (6_260_000, 6.26),
        (1_000_000, 1.0),
        (1, 0.000_001),
        (16_731_234, 16.731_234),
    ] {
        let value = sized(scaled);

        assert!(
            (value["areaKm2"].as_f64().unwrap() - km2).abs() < 1e-9,
            "{scaled}"
        );
    }
}

#[test]
fn an_absurdly_large_area_is_clamped_instead_of_overflowing() {
    let value = sized(u64::MAX);

    let km2 = value["areaKm2"].as_f64().unwrap();
    assert!(km2.is_finite() && km2 > 4_000.0);
}

#[test]
fn counts_carry_their_total() {
    let value = sized(1_000_000);

    assert_eq!(value["counts"]["total"], 3);
    assert_eq!(value["counts"]["cafe"], 1);
}

#[test]
fn six_factors_come_in_domain_order_with_weights_summing_to_one_hundred() {
    let value = sized(1_000_000);

    let factors = value["factors"].as_array().unwrap();
    let codes: Vec<&str> = factors
        .iter()
        .map(|factor| factor["code"].as_str().unwrap())
        .collect();
    assert_eq!(codes, ["D", "F", "P", "K", "A", "G"]);
    let weights: u64 = factors
        .iter()
        .map(|factor| factor["weight"].as_u64().unwrap())
        .sum();
    assert_eq!(weights, 100);
}

#[test]
fn empty_reasons_and_risks_stay_empty_arrays() {
    let mut record = area_record(1, "Alfa", [500_000; 6]);
    record.facts.reasons.clear();
    record.facts.risks.clear();
    let board = score_areas(Profile::Coffee, vec![record]).expect("valid record");

    let value = serde_json::to_value(AreaDetailResponse::from(&detail_of(&board[0]))).unwrap();

    assert_eq!(value["reasons"], serde_json::json!([]));
    assert_eq!(value["risks"], serde_json::json!([]));
}
