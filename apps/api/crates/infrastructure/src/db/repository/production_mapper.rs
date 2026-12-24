use std::str::FromStr;

use chrono::{DateTime, Utc};
use pandu_domain::StorageError;
use pandu_domain::menu::Unit;
use pandu_domain::production::{
    CUSTOM_CHOICE, Criterion, PlanLine, Preset, ProductionPlan, WeightSetting, Weights,
};
use sea_orm::ActiveValue::Set;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::db::entities::{production_plan, production_weight};

const UNREADABLE_PRODUCTION: &str = "data produksi tersimpan tidak terbaca";

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct StoredLine {
    menu_item_id: Uuid,
    name: String,
    unit: String,
    quantity: u32,
}

fn corrupt<E>(_: E) -> StorageError {
    StorageError::Corrupt(UNREADABLE_PRODUCTION.to_owned())
}

pub fn to_setting(model: &production_weight::Model) -> Result<WeightSetting, StorageError> {
    if model.preset != CUSTOM_CHOICE {
        return Preset::from_str(&model.preset)
            .map(WeightSetting::Preset)
            .map_err(corrupt);
    }
    let stored = [
        model.jual,
        model.margin,
        model.tumbuh,
        model.putar,
        model.biaya,
        model.basi,
    ];
    Weights::new(stored.map(i64::from))
        .map(WeightSetting::Custom)
        .map_err(corrupt)
}

pub fn weight_active_model(
    business_id: Uuid,
    setting: &WeightSetting,
    at: DateTime<Utc>,
) -> Result<production_weight::ActiveModel, StorageError> {
    let weights = setting.weights();
    let share = |criterion: Criterion| i16::try_from(weights.get(criterion)).map_err(corrupt);
    Ok(production_weight::ActiveModel {
        business_id: Set(business_id),
        preset: Set(setting.code().to_owned()),
        jual: Set(share(Criterion::AverageSales)?),
        margin: Set(share(Criterion::Margin)?),
        tumbuh: Set(share(Criterion::Growth)?),
        putar: Set(share(Criterion::StockTurnover)?),
        biaya: Set(share(Criterion::ProductionCost)?),
        basi: Set(share(Criterion::SpoilageRisk)?),
        updated_at: Set(at.fixed_offset()),
    })
}

pub fn to_plan(model: production_plan::Model) -> Result<ProductionPlan, StorageError> {
    let stored: Vec<StoredLine> = serde_json::from_value(model.lines).map_err(corrupt)?;
    let lines = stored
        .into_iter()
        .map(|line| {
            Ok(PlanLine {
                menu_item_id: line.menu_item_id,
                name: line.name,
                unit: Unit::from_str(&line.unit).map_err(corrupt)?,
                quantity: line.quantity,
            })
        })
        .collect::<Result<Vec<_>, StorageError>>()?;
    Ok(ProductionPlan {
        id: model.id,
        business_id: model.business_id,
        plan_date: model.plan_date,
        approved_at: model.approved_at.with_timezone(&Utc),
        lines,
    })
}

pub fn plan_active_model(
    plan: &ProductionPlan,
) -> Result<production_plan::ActiveModel, StorageError> {
    let lines: Vec<StoredLine> = plan
        .lines
        .iter()
        .map(|line| StoredLine {
            menu_item_id: line.menu_item_id,
            name: line.name.clone(),
            unit: line.unit.as_str().to_owned(),
            quantity: line.quantity,
        })
        .collect();
    Ok(production_plan::ActiveModel {
        id: Set(plan.id),
        business_id: Set(plan.business_id),
        plan_date: Set(plan.plan_date),
        lines: Set(serde_json::to_value(lines).map_err(corrupt)?),
        approved_at: Set(plan.approved_at.fixed_offset()),
    })
}
