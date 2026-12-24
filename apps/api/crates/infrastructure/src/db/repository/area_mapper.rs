use pandu_domain::StorageError;
use pandu_domain::area::density::AREA_SCALE;
use pandu_domain::area::{AreaRecord, FactorSet, FnbCounts, ProfileFacts};

use super::area_rows::{AreaRow, FactorRow};

const SQUARE_METERS_PER_SQUARE_KILOMETRE: u64 = 1_000_000;

const _: () = assert!(AREA_SCALE == SQUARE_METERS_PER_SQUARE_KILOMETRE);

fn corrupt(area_id: i16, reason: &str) -> StorageError {
    StorageError::Corrupt(format!("area {area_id}: {reason}"))
}

fn count(area_id: i16, value: i32, column: &str) -> Result<u32, StorageError> {
    u32::try_from(value).map_err(|_| corrupt(area_id, &format!("{column} negatif")))
}

pub fn scaled_km2(area_id: i16, square_meters: i64) -> Result<u64, StorageError> {
    u64::try_from(square_meters).map_err(|_| corrupt(area_id, "luas tidak valid"))
}

pub fn to_record(area: AreaRow, factor: FactorRow) -> Result<AreaRecord, StorageError> {
    let id = area.id;
    let factors = FactorSet::from_scaled(
        [
            factor.factor_d,
            factor.factor_f,
            factor.factor_p,
            factor.factor_k,
            factor.factor_a,
            factor.factor_g,
        ]
        .map(i64::from),
    )
    .map_err(|error| corrupt(id, &error.to_string()))?;
    Ok(AreaRecord {
        id,
        name: area.name,
        population: count(id, area.population, "penduduk")?,
        area_km2_scaled: scaled_km2(id, area.area_m2)?,
        counts: FnbCounts {
            cafe: count(id, area.count_cafe, "jumlah kafe")?,
            restaurant: count(id, area.count_restaurant, "jumlah restoran")?,
            snack: count(id, area.count_snack, "jumlah kedai camilan")?,
        },
        facts: ProfileFacts {
            factors,
            confidence: factor.confidence,
            competitors: count(id, factor.competitors, "pesaing")?,
            competitors_certain: count(id, factor.competitors_certain, "pesaing pasti")?,
            potential_customers: count(id, factor.potential_customers, "calon pelanggan")?,
            reasons: factor.reasons,
            risks: factor.risks,
        },
    })
}
