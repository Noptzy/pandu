use serde::{Deserialize, de::DeserializeOwned};
use serde_json::Value;

use crate::error::BootstrapError;

#[derive(Deserialize)]
pub struct Collection<T> {
    pub features: Vec<T>,
}

#[derive(Deserialize)]
pub struct AreaFeature {
    pub properties: AreaProperties,
    pub geometry: Value,
}

#[derive(Deserialize)]
pub struct AreaProperties {
    pub id: i16,
    pub name: String,
}

#[derive(Deserialize)]
pub struct AreaFacts {
    pub id: i16,
    pub name: String,
    pub population: i32,
    pub area_km2: f64,
    pub counts: Counts,
    pub profiles: Profiles,
}

#[derive(Debug, Deserialize)]
pub struct Counts {
    pub cafe: i32,
    pub restaurant: i32,
    pub snack: i32,
}

#[derive(Deserialize)]
pub struct Profiles {
    pub coffee: ProfileFacts,
    pub eatery: ProfileFacts,
}

#[derive(Deserialize)]
pub struct ProfileFacts {
    pub factors: Factors,
    pub confidence: String,
    pub competitors: i32,
    pub competitors_certain: i32,
    pub potential_customers: i32,
    pub reasons: Vec<String>,
    pub risks: Vec<String>,
}

#[derive(Deserialize)]
pub struct Factors {
    #[serde(rename = "D")]
    pub d: f64,
    #[serde(rename = "F")]
    pub f: f64,
    #[serde(rename = "P")]
    pub p: f64,
    #[serde(rename = "K")]
    pub k: f64,
    #[serde(rename = "A")]
    pub a: f64,
    #[serde(rename = "G")]
    pub g: f64,
}

#[derive(Deserialize)]
pub struct PointFeature<P> {
    pub properties: P,
    pub geometry: PointGeometry,
}

#[derive(Deserialize)]
pub struct PointGeometry {
    pub coordinates: (f64, f64),
}

pub trait PointProperties {
    fn into_label_and_name(self) -> (String, String);
}

#[derive(Deserialize)]
pub struct FnbProperties {
    pub category: String,
    pub name: String,
}

impl PointProperties for FnbProperties {
    fn into_label_and_name(self) -> (String, String) {
        (self.category, self.name)
    }
}

#[derive(Deserialize)]
pub struct PullerProperties {
    pub kind: String,
    pub name: String,
}

impl PointProperties for PullerProperties {
    fn into_label_and_name(self) -> (String, String) {
        (self.kind, self.name)
    }
}

pub fn parse_json<T: DeserializeOwned>(file: &str, text: &str) -> Result<T, BootstrapError> {
    let mut deserializer = serde_json::Deserializer::from_str(text);
    let value = serde_path_to_error::deserialize(&mut deserializer)
        .map_err(|error| describe(file, &error.path().to_string(), &error.inner().to_string()))?;
    deserializer
        .end()
        .map_err(|error| BootstrapError::seed(file, error.to_string()))?;
    Ok(value)
}

fn describe(file: &str, path: &str, reason: &str) -> BootstrapError {
    if path == "." {
        BootstrapError::seed(file, reason)
    } else {
        BootstrapError::seed(file, format!("{path}: {reason}"))
    }
}
