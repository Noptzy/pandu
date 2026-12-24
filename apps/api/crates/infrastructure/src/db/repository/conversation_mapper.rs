use pandu_domain::StorageError;
use pandu_domain::conversation::{MapEffect, MapMode, PlanRow, StepStatus, StoredStep};
use sea_orm::prelude::Json;
use serde::{Deserialize, Serialize};

use crate::db::entities::assistant_step;

const UNREADABLE_TURN: &str = "percakapan tersimpan tidak terbaca";

#[derive(Serialize, Deserialize)]
struct StoredMap {
    mode: Option<String>,
    select: Option<i16>,
    compare: Vec<i16>,
}

#[derive(Serialize, Deserialize)]
struct StoredRow {
    name: String,
    unit: String,
    stock: u32,
    daily_sales: f64,
    quantity: u32,
}

#[must_use]
pub fn corrupt<E>(_: E) -> StorageError {
    StorageError::Corrupt(UNREADABLE_TURN.to_owned())
}

pub fn encode_map(effect: &MapEffect) -> Result<Json, StorageError> {
    serde_json::to_value(StoredMap {
        mode: effect.mode.map(|mode| mode.as_str().to_owned()),
        select: effect.select,
        compare: effect.compare.clone(),
    })
    .map_err(corrupt)
}

pub fn decode_map(value: Json) -> Result<MapEffect, StorageError> {
    let stored: StoredMap = serde_json::from_value(value).map_err(corrupt)?;
    let mode = stored
        .mode
        .map(|code| MapMode::parse(&code).ok_or_else(|| corrupt(())))
        .transpose()?;
    Ok(MapEffect {
        mode,
        select: stored.select,
        compare: stored.compare,
    })
}

pub fn encode_production(rows: &[PlanRow]) -> Result<Json, StorageError> {
    let stored: Vec<StoredRow> = rows
        .iter()
        .map(|row| StoredRow {
            name: row.name.clone(),
            unit: row.unit.as_str().to_owned(),
            stock: row.stock,
            daily_sales: row.daily_sales,
            quantity: row.quantity,
        })
        .collect();
    serde_json::to_value(stored).map_err(corrupt)
}

pub fn decode_production(value: Json) -> Result<Vec<PlanRow>, StorageError> {
    let stored: Vec<StoredRow> = serde_json::from_value(value).map_err(corrupt)?;
    stored
        .into_iter()
        .map(|row| {
            Ok(PlanRow {
                unit: row.unit.parse().map_err(corrupt)?,
                name: row.name,
                stock: row.stock,
                daily_sales: row.daily_sales,
                quantity: row.quantity,
            })
        })
        .collect()
}

pub fn to_step(model: assistant_step::Model) -> Result<StoredStep, StorageError> {
    Ok(StoredStep {
        status: StepStatus::parse(&model.status).ok_or_else(|| corrupt(()))?,
        title: model.title,
        detail: model.detail,
    })
}
