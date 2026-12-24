use chrono::NaiveDate;
use pandu_domain::StorageError;
use pandu_domain::approval::{ActionKind, ApprovalAction, ProductionLine};
use pandu_domain::area::Profile;
use sea_orm::prelude::Json;
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

const UNREADABLE_ACTION: &str = "aksi persetujuan tersimpan tidak terbaca";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Watchlist {
    area_id: u32,
    profile: String,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Line {
    menu_item_id: Uuid,
    quantity: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Plan {
    plan_date: NaiveDate,
    lines: Vec<Line>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Duplicates {
    sale_ids: Vec<Uuid>,
}

fn corrupt<E>(_: E) -> StorageError {
    StorageError::Corrupt(UNREADABLE_ACTION.to_owned())
}

#[must_use]
pub fn encode_action(action: &ApprovalAction) -> Json {
    match action {
        ApprovalAction::SaveWatchlist { area_id, profile } => {
            json!({ "areaId": area_id, "profile": profile.as_str() })
        }
        ApprovalAction::SaveProductionPlan { plan_date, lines } => {
            let lines: Vec<Line> = lines
                .iter()
                .map(|line| Line {
                    menu_item_id: line.menu_item_id,
                    quantity: line.quantity,
                })
                .collect();
            json!({ "planDate": plan_date, "lines": lines })
        }
        ApprovalAction::DeleteDuplicateSales { sale_ids } => json!({ "saleIds": sale_ids }),
    }
}

pub fn decode_action(kind: &str, payload: Json) -> Result<ApprovalAction, StorageError> {
    let action = match kind.parse::<ActionKind>().map_err(corrupt)? {
        ActionKind::SaveWatchlist => {
            let stored: Watchlist = serde_json::from_value(payload).map_err(corrupt)?;
            ApprovalAction::SaveWatchlist {
                area_id: stored.area_id,
                profile: stored.profile.parse::<Profile>().map_err(corrupt)?,
            }
        }
        ActionKind::SaveProductionPlan => {
            let stored: Plan = serde_json::from_value(payload).map_err(corrupt)?;
            let lines = stored.lines.into_iter().map(|line| ProductionLine {
                menu_item_id: line.menu_item_id,
                quantity: line.quantity,
            });
            ApprovalAction::SaveProductionPlan {
                plan_date: stored.plan_date,
                lines: lines.collect(),
            }
        }
        ActionKind::DeleteDuplicateSales => {
            let stored: Duplicates = serde_json::from_value(payload).map_err(corrupt)?;
            ApprovalAction::DeleteDuplicateSales {
                sale_ids: stored.sale_ids,
            }
        }
    };
    action.validate().map_err(corrupt)?;
    Ok(action)
}
