use pandu_domain::StorageError;
use pandu_domain::area::{AreaGeometry, AreaShape, Ring};
use serde::Deserialize;

use super::area_shape_rows::AreaShapeRow;

const MIN_RING_POSITIONS: usize = 4;

#[derive(Deserialize)]
#[serde(tag = "type")]
enum StoredGeometry {
    Polygon { coordinates: Vec<Ring> },
    MultiPolygon { coordinates: Vec<Vec<Ring>> },
}

fn corrupt(id: i16, reason: &str) -> StorageError {
    StorageError::Corrupt(format!("geometri area {id}: {reason}"))
}

fn check_rings(id: i16, rings: &[Ring]) -> Result<(), StorageError> {
    if rings.is_empty() || rings.iter().any(|ring| ring.len() < MIN_RING_POSITIONS) {
        return Err(corrupt(id, "cincin batas kurang dari 4 titik"));
    }
    Ok(())
}

pub fn to_shape(row: AreaShapeRow) -> Result<AreaShape, StorageError> {
    let stored: StoredGeometry = serde_json::from_value(row.geometry)
        .map_err(|_| corrupt(row.id, "bukan Polygon atau MultiPolygon yang terbaca"))?;
    let geometry = match stored {
        StoredGeometry::Polygon { coordinates } => {
            check_rings(row.id, &coordinates)?;
            AreaGeometry::Polygon(coordinates)
        }
        StoredGeometry::MultiPolygon { coordinates } => {
            if coordinates.is_empty() {
                return Err(corrupt(row.id, "MultiPolygon kosong"));
            }
            for polygon in &coordinates {
                check_rings(row.id, polygon)?;
            }
            AreaGeometry::MultiPolygon(coordinates)
        }
    };
    Ok(AreaShape {
        id: row.id,
        name: row.name,
        geometry,
    })
}
