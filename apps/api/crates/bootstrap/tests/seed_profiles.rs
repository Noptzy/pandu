#[path = "common/profile.rs"]
mod profile;

use pandu_bootstrap::error::BootstrapError;
use pandu_bootstrap::seed_model::ProfileSeed;
use pandu_bootstrap::seed_profiles::{invalid, non_negative, profile_seed};
use pandu_bootstrap::seed_raw::ProfileFacts;
use serde_json::{Value, json};

const PLACE: &str = "area 3 (Area 3)";

fn facts_from(value: &Value) -> ProfileFacts {
    serde_json::from_value(value.clone()).expect("profile facts deserialize")
}

fn seed_with(change: impl Fn(&mut Value)) -> Result<ProfileSeed, BootstrapError> {
    let mut value = profile::profile_facts();
    change(&mut value);
    profile_seed("coffee", facts_from(&value), PLACE)
}

fn rejection(change: impl Fn(&mut Value)) -> String {
    seed_with(change)
        .expect_err("profile is rejected")
        .to_string()
}

#[test]
fn stores_integer_and_decimal_factors_as_ten_thousandths() {
    let factors = seed_with(|_| {}).expect("valid profile").factors;
    assert_eq!(factors.d, 1_000_000);
    assert_eq!(factors.f, 379_310);
    assert_eq!(factors.p, 0);
    assert_eq!(factors.k, 125_000);
    assert_eq!(factors.a, 999_999);
    assert_eq!(factors.g, 1);
}

#[test]
fn keeps_the_texts_and_counts() {
    let seed = seed_with(|_| {}).expect("valid profile");
    assert_eq!(seed.profile, "coffee");
    assert_eq!(seed.confidence, "Tinggi");
    assert_eq!(seed.competitors, 80);
    assert_eq!(seed.competitors_certain, 58);
    assert_eq!(seed.potential_customers, 64860);
    assert_eq!(seed.reasons, ["alasan satu", "alasan dua"]);
    assert_eq!(seed.risks, ["risiko satu"]);
}

#[test]
fn accepts_empty_reasons_and_risks() {
    let seed = seed_with(|value| {
        value["reasons"] = json!([]);
        value["risks"] = json!([]);
    })
    .expect("valid profile");
    assert!(seed.reasons.is_empty() && seed.risks.is_empty());
}

#[test]
fn accepts_the_exact_ends_of_the_factor_range() {
    let factors = seed_with(|value| {
        value["factors"]["D"] = json!(0);
        value["factors"]["F"] = json!(100.0);
    })
    .expect("valid profile")
    .factors;
    assert_eq!((factors.d, factors.f), (0, 1_000_000));
}

#[test]
fn rejects_a_factor_above_one_hundred_naming_place_and_field() {
    let text = rejection(|value| value["factors"]["D"] = json!(100.0001));
    assert!(
        text.contains(PLACE) && text.contains("coffee") && text.contains("factors.D"),
        "{text}"
    );
}

#[test]
fn rejects_a_negative_factor() {
    let text = rejection(|value| value["factors"]["A"] = json!(-1));
    assert!(text.contains("factors.A"), "{text}");
}

#[test]
fn certain_competitors_may_equal_all_competitors() {
    assert!(seed_with(|value| value["competitors_certain"] = json!(80)).is_ok());
}

#[test]
fn rejects_certain_competitors_above_all_competitors() {
    let text = rejection(|value| value["competitors_certain"] = json!(81));
    assert!(
        text.contains("competitors_certain exceeds competitors"),
        "{text}"
    );
}

#[test]
fn rejects_negative_counts() {
    assert!(
        rejection(|value| value["competitors"] = json!(-1))
            .contains("competitors must not be negative")
    );
    assert!(
        rejection(|value| value["potential_customers"] = json!(-1)).contains("potential_customers")
    );
}

#[test]
fn rejects_a_blank_confidence() {
    assert!(rejection(|value| value["confidence"] = json!("  ")).contains("confidence is blank"));
}

#[test]
fn non_negative_accepts_zero_and_rejects_below() {
    assert_eq!(
        non_negative(PLACE, "population", 0).expect("zero is fine"),
        0
    );
    let text = non_negative(PLACE, "population", -1)
        .expect_err("negative fails")
        .to_string();
    assert!(text.contains("population must not be negative"), "{text}");
}

#[test]
fn invalid_names_the_facts_file_the_place_and_the_field() {
    let text = invalid(PLACE, "population", "is odd").to_string();
    assert!(
        text.contains("area-facts.json")
            && text.contains(PLACE)
            && text.contains("population is odd"),
        "{text}"
    );
}
