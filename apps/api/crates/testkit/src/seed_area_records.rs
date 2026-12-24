use std::fs;
use std::path::Path;

use pandu_domain::area::density::AREA_SCALE;
use pandu_domain::area::factors::FACTOR_SCALE;
use pandu_domain::area::{AreaRecord, FactorKey, FactorSet, FnbCounts, Profile, ProfileFacts};
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GoldenScore {
    pub id: i16,
    pub score: u8,
    pub rank: u8,
}

fn read_json(relative: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
    let text = fs::read_to_string(path).expect("seed file is readable");
    serde_json::from_str(&text).expect("seed file is valid json")
}

fn scaled(value: &Value, scale: u32) -> i64 {
    let exact = value.as_f64().expect("seed value is a number");
    let rounded = (exact * f64::from(scale)).round();
    format!("{rounded:.0}")
        .parse()
        .expect("scaled value is an integer")
}

fn whole(value: &Value) -> u32 {
    u32::try_from(value.as_u64().expect("seed value is a whole number")).expect("value fits")
}

fn text(value: &Value) -> String {
    value.as_str().expect("seed value is text").to_owned()
}

fn texts(value: &Value) -> Vec<String> {
    value
        .as_array()
        .expect("seed value is a list")
        .iter()
        .map(text)
        .collect()
}

fn area_id(row: &Value) -> i16 {
    i16::try_from(row["id"].as_i64().expect("area id")).expect("area id fits")
}

fn record(area: &Value, profile: Profile) -> AreaRecord {
    let facts = &area["profiles"][profile.as_str()];
    let counts = &area["counts"];
    let area_scale = u32::try_from(AREA_SCALE).expect("area scale fits");
    AreaRecord {
        id: area_id(area),
        name: text(&area["name"]),
        population: whole(&area["population"]),
        area_km2_scaled: u64::try_from(scaled(&area["area_km2"], area_scale))
            .expect("area is positive"),
        counts: FnbCounts {
            cafe: whole(&counts["cafe"]),
            restaurant: whole(&counts["restaurant"]),
            snack: whole(&counts["snack"]),
        },
        facts: ProfileFacts {
            factors: FactorSet::from_scaled(
                FactorKey::ALL.map(|key| scaled(&facts["factors"][key.code()], FACTOR_SCALE)),
            )
            .expect("seed factors are valid"),
            confidence: text(&facts["confidence"]),
            competitors: whole(&facts["competitors"]),
            competitors_certain: whole(&facts["competitors_certain"]),
            potential_customers: whole(&facts["potential_customers"]),
            reasons: texts(&facts["reasons"]),
            risks: texts(&facts["risks"]),
        },
    }
}

#[must_use]
pub fn seed_area_records(profile: Profile) -> Vec<AreaRecord> {
    read_json("../bootstrap/seed/area-facts.json")
        .as_array()
        .expect("area rows")
        .iter()
        .map(|area| record(area, profile))
        .collect()
}

#[must_use]
pub fn golden_scores(profile: Profile) -> Vec<GoldenScore> {
    read_json("fixtures/golden-scores.json")[profile.as_str()]
        .as_array()
        .expect("golden rows")
        .iter()
        .map(|row| GoldenScore {
            id: area_id(row),
            score: u8::try_from(whole(&row["score"])).expect("golden score fits"),
            rank: u8::try_from(whole(&row["rank"])).expect("golden rank fits"),
        })
        .collect()
}
