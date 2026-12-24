use std::path::Path;

use crate::error::BootstrapError;
use crate::seed_areas::parse_areas;
use crate::seed_model::{
    AREA_FACTS_FILE, AREAS_FILE, CROWD_PULLERS_FILE, FNB_POINTS_FILE, SeedData,
};
use crate::seed_points::{parse_crowd_pullers, parse_fnb_points};

pub async fn read_seed(dir: &Path) -> Result<SeedData, BootstrapError> {
    let geometry = read_file(dir, AREAS_FILE).await?;
    let facts = read_file(dir, AREA_FACTS_FILE).await?;
    let fnb_points = read_file(dir, FNB_POINTS_FILE).await?;
    let crowd_pullers = read_file(dir, CROWD_PULLERS_FILE).await?;
    Ok(SeedData {
        areas: parse_areas(&geometry, &facts)?,
        fnb_points: parse_fnb_points(&fnb_points)?,
        crowd_pullers: parse_crowd_pullers(&crowd_pullers)?,
    })
}

async fn read_file(dir: &Path, name: &str) -> Result<String, BootstrapError> {
    let path = dir.join(name);
    tokio::fs::read_to_string(&path).await.map_err(|error| {
        BootstrapError::seed(name, format!("cannot read {}: {error}", path.display()))
    })
}
