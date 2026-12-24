use serde_json::Value;

pub const AREAS_FILE: &str = "areas.geojson";
pub const AREA_FACTS_FILE: &str = "area-facts.json";
pub const FNB_POINTS_FILE: &str = "fnb-points.geojson";
pub const CROWD_PULLERS_FILE: &str = "crowd-pullers.geojson";

pub const EXPECTED_AREAS: usize = 30;
pub const EXPECTED_FNB_POINTS: usize = 5775;
pub const EXPECTED_CROWD_PULLERS: usize = 2161;

pub const FNB_CATEGORIES: [&str; 3] = ["cafe", "restaurant", "snack"];
pub const PULLER_KINDS: [&str; 4] = ["campus", "office", "mall", "school"];

pub const FACTOR_SCALE: f64 = 10_000.0;
pub const FACTOR_MAX_UNITS: i32 = 1_000_000;
pub const AREA_SCALE: f64 = 1_000_000.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FactorUnits {
    pub d: i32,
    pub f: i32,
    pub p: i32,
    pub k: i32,
    pub a: i32,
    pub g: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ProfileSeed {
    pub profile: &'static str,
    pub factors: FactorUnits,
    pub confidence: String,
    pub competitors: i32,
    pub competitors_certain: i32,
    pub potential_customers: i32,
    pub reasons: Vec<String>,
    pub risks: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AreaSeed {
    pub id: i16,
    pub name: String,
    pub population: i32,
    pub area_m2: i64,
    pub count_cafe: i32,
    pub count_restaurant: i32,
    pub count_snack: i32,
    pub geometry: Value,
    pub profiles: [ProfileSeed; 2],
}

#[derive(Debug, Clone, PartialEq)]
pub struct PointSeed {
    pub label: String,
    pub name: String,
    pub lon: f64,
    pub lat: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SeedData {
    pub areas: Vec<AreaSeed>,
    pub fnb_points: Vec<PointSeed>,
    pub crowd_pullers: Vec<PointSeed>,
}

#[must_use]
pub fn factor_units(value: f64) -> Option<i32> {
    let scaled = (value * FACTOR_SCALE).round();
    format!("{scaled}")
        .parse::<i32>()
        .ok()
        .filter(|units| (0..=FACTOR_MAX_UNITS).contains(units))
}

#[must_use]
pub fn area_square_meters(area_km2: f64) -> Option<i64> {
    let scaled = (area_km2 * AREA_SCALE).round();
    format!("{scaled}")
        .parse::<i64>()
        .ok()
        .filter(|square_meters| *square_meters > 0)
}
