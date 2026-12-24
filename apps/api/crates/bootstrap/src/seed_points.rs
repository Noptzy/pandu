use std::collections::HashSet;

use serde::de::DeserializeOwned;

use crate::error::BootstrapError;
use crate::seed_model::{
    CROWD_PULLERS_FILE, EXPECTED_CROWD_PULLERS, EXPECTED_FNB_POINTS, FNB_CATEGORIES,
    FNB_POINTS_FILE, PULLER_KINDS, PointSeed,
};
use crate::seed_raw::{
    Collection, FnbProperties, PointFeature, PointProperties, PullerProperties, parse_json,
};

pub fn parse_fnb_points(text: &str) -> Result<Vec<PointSeed>, BootstrapError> {
    parse_points::<FnbProperties>(FNB_POINTS_FILE, text, EXPECTED_FNB_POINTS, &FNB_CATEGORIES)
}

pub fn parse_crowd_pullers(text: &str) -> Result<Vec<PointSeed>, BootstrapError> {
    parse_points::<PullerProperties>(
        CROWD_PULLERS_FILE,
        text,
        EXPECTED_CROWD_PULLERS,
        &PULLER_KINDS,
    )
}

fn parse_points<P>(
    file: &str,
    text: &str,
    expected: usize,
    labels: &[&str],
) -> Result<Vec<PointSeed>, BootstrapError>
where
    P: PointProperties + DeserializeOwned,
{
    let collection: Collection<PointFeature<P>> = parse_json(file, text)?;
    if collection.features.len() != expected {
        return Err(BootstrapError::seed(
            file,
            format!(
                "expected {expected} points, found {}",
                collection.features.len()
            ),
        ));
    }
    let mut seen = HashSet::with_capacity(expected);
    collection
        .features
        .into_iter()
        .enumerate()
        .map(|(index, feature)| {
            let (label, name) = feature.properties.into_label_and_name();
            let (lon, lat) = feature.geometry.coordinates;
            let place = format!("features[{index}] ({name})");
            if !labels.contains(&label.as_str()) {
                return Err(BootstrapError::seed(
                    file,
                    format!("{place}: unknown label {label:?}, expected one of {labels:?}"),
                ));
            }
            if !(lon.is_finite() && lat.is_finite() && lon.abs() <= 180.0 && lat.abs() <= 90.0) {
                return Err(BootstrapError::seed(
                    file,
                    format!("{place}: coordinates [{lon}, {lat}] are outside the valid range"),
                ));
            }
            if !seen.insert((label.clone(), name.clone(), lon.to_bits(), lat.to_bits())) {
                return Err(BootstrapError::seed(
                    file,
                    format!("{place}: duplicate point"),
                ));
            }
            Ok(PointSeed {
                label,
                name,
                lon,
                lat,
            })
        })
        .collect()
}
