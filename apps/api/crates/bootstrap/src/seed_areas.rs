use crate::error::BootstrapError;
use crate::seed_model::{
    AREA_FACTS_FILE, AREAS_FILE, AreaSeed, EXPECTED_AREAS, area_square_meters,
};
use crate::seed_profiles::{invalid, non_negative, profile_seed};
use crate::seed_raw::{AreaFacts, AreaFeature, Collection, parse_json};

pub fn parse_areas(geometry_text: &str, facts_text: &str) -> Result<Vec<AreaSeed>, BootstrapError> {
    let shapes: Collection<AreaFeature> = parse_json(AREAS_FILE, geometry_text)?;
    let facts: Vec<AreaFacts> = parse_json(AREA_FACTS_FILE, facts_text)?;
    let shapes = order_by_id(AREAS_FILE, shapes.features, |shape| shape.properties.id)?;
    let facts = order_by_id(AREA_FACTS_FILE, facts, |record| record.id)?;
    shapes
        .into_iter()
        .zip(facts)
        .map(|(shape, record)| area_seed(shape, record))
        .collect()
}

fn order_by_id<T>(
    file: &str,
    items: Vec<T>,
    id_of: impl Fn(&T) -> i16,
) -> Result<Vec<T>, BootstrapError> {
    if items.len() != EXPECTED_AREAS {
        return Err(BootstrapError::seed(
            file,
            format!("expected {EXPECTED_AREAS} areas, found {}", items.len()),
        ));
    }
    let mut slots: Vec<Option<T>> = (0..EXPECTED_AREAS).map(|_| None).collect();
    for item in items {
        let id = id_of(&item);
        let slot = usize::try_from(id)
            .ok()
            .and_then(|index| slots.get_mut(index))
            .ok_or_else(|| {
                BootstrapError::seed(
                    file,
                    format!("area id {id} is outside 0 to {}", EXPECTED_AREAS - 1),
                )
            })?;
        if slot.replace(item).is_some() {
            return Err(BootstrapError::seed(
                file,
                format!("area id {id} appears twice"),
            ));
        }
    }
    slots
        .into_iter()
        .enumerate()
        .map(|(id, slot)| {
            slot.ok_or_else(|| BootstrapError::seed(file, format!("area id {id} is missing")))
        })
        .collect()
}

fn area_seed(shape: AreaFeature, record: AreaFacts) -> Result<AreaSeed, BootstrapError> {
    let place = format!("area {} ({})", record.id, record.name);
    if record.name.trim().is_empty() {
        return Err(invalid(&place, "name", "is blank"));
    }
    if shape.properties.name != record.name {
        return Err(invalid(
            &place,
            "name",
            &format!("differs from {AREAS_FILE} ({})", shape.properties.name),
        ));
    }
    if !is_polygon(&shape.geometry) {
        return Err(BootstrapError::seed(
            AREAS_FILE,
            format!("{place}: geometry must be a Polygon or MultiPolygon"),
        ));
    }
    let area_m2 = area_square_meters(record.area_km2).ok_or_else(|| {
        invalid(
            &place,
            "area_km2",
            &format!(
                "{} must be greater than 0 and fit in square meters",
                record.area_km2
            ),
        )
    })?;
    let profiles = [
        profile_seed("coffee", record.profiles.coffee, &place)?,
        profile_seed("eatery", record.profiles.eatery, &place)?,
    ];
    Ok(AreaSeed {
        id: record.id,
        population: non_negative(&place, "population", record.population)?,
        count_cafe: non_negative(&place, "counts.cafe", record.counts.cafe)?,
        count_restaurant: non_negative(&place, "counts.restaurant", record.counts.restaurant)?,
        count_snack: non_negative(&place, "counts.snack", record.counts.snack)?,
        area_m2,
        name: record.name,
        geometry: shape.geometry,
        profiles,
    })
}

fn is_polygon(geometry: &serde_json::Value) -> bool {
    let kind = geometry.get("type").and_then(serde_json::Value::as_str);
    matches!(kind, Some("Polygon" | "MultiPolygon"))
        && geometry
            .get("coordinates")
            .is_some_and(serde_json::Value::is_array)
}
