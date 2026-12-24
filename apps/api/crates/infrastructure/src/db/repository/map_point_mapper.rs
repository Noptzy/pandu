use pandu_domain::StorageError;
use pandu_domain::area::{CrowdPuller, CrowdPullerKind, FnbCategory, FnbPoint};

use super::map_point_rows::{CrowdPullerRow, FnbPointRow};

pub fn to_fnb_point(row: FnbPointRow) -> Result<FnbPoint, StorageError> {
    let category = FnbCategory::from_code(&row.category).ok_or_else(|| {
        StorageError::Corrupt(format!("kategori {:?} tidak dikenal", row.category))
    })?;
    Ok(FnbPoint {
        category,
        name: row.name,
        lon: row.lon,
        lat: row.lat,
    })
}

pub fn to_crowd_puller(row: CrowdPullerRow) -> Result<CrowdPuller, StorageError> {
    let kind = CrowdPullerKind::from_code(&row.kind)
        .ok_or_else(|| StorageError::Corrupt(format!("jenis {:?} tidak dikenal", row.kind)))?;
    Ok(CrowdPuller {
        kind,
        name: row.name,
        lon: row.lon,
        lat: row.lat,
    })
}
