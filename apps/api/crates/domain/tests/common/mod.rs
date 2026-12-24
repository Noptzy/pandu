use std::fs;
use std::path::Path;

use pandu_domain::area::factors::FACTOR_SCALE;
use pandu_domain::area::{FactorKey, FactorSet, Profile};
use serde_json::Value;

pub struct Fixture {
    pub name: String,
    pub factors: FactorSet,
    pub label: String,
    pub golden_score: u8,
    pub golden_rank: u8,
}

pub fn read_json(relative: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
    let text = fs::read_to_string(path).expect("seed file is readable");
    serde_json::from_str(&text).expect("seed file is valid json")
}

pub fn integer(value: &Value) -> i64 {
    value.as_i64().expect("seed value is an integer")
}

fn scaled_factor(value: &Value) -> i64 {
    let exact = value.as_f64().expect("seed factor is a number");
    let rounded = (exact * f64::from(FACTOR_SCALE)).round();
    format!("{rounded:.0}")
        .parse()
        .expect("scaled factor is an integer")
}

pub fn fixtures(profile: Profile) -> Vec<Fixture> {
    let facts = read_json("../bootstrap/seed/area-facts.json");
    let golden = read_json("../testkit/fixtures/golden-scores.json");
    let golden_rows = golden[profile.as_str()].as_array().expect("golden rows");
    facts
        .as_array()
        .expect("area rows")
        .iter()
        .map(|area| {
            let entry = &area["profiles"][profile.as_str()];
            let id = area["id"].as_u64().expect("area id");
            let golden_row = golden_rows
                .iter()
                .find(|row| row["id"].as_u64() == Some(id))
                .expect("golden row for area");
            Fixture {
                name: area["name"].as_str().expect("area name").to_owned(),
                factors: FactorSet::from_scaled(
                    FactorKey::ALL.map(|key| scaled_factor(&entry["factors"][key.code()])),
                )
                .expect("seed factors are valid"),
                label: entry["label"].as_str().expect("label").to_owned(),
                golden_score: u8::try_from(integer(&golden_row["score"])).expect("golden score"),
                golden_rank: u8::try_from(integer(&golden_row["rank"])).expect("golden rank"),
            }
        })
        .collect()
}
