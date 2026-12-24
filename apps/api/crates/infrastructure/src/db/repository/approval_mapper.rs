use chrono::Utc;
use pandu_domain::StorageError;
use pandu_domain::approval::{ActionSummary, ApprovalRecord, Detail};
use pandu_domain::approval::{Approval, ApprovalState, ApprovalStatus, Decision};
use sea_orm::ActiveValue::Set;
use sea_orm::prelude::Json;
use serde::{Deserialize, Serialize};

use super::approval_payload::{decode_action, encode_action};
use crate::db::entities::approval;

const UNREADABLE_APPROVAL: &str = "persetujuan tersimpan tidak terbaca";

#[derive(Serialize, Deserialize)]
struct StoredDetail {
    label: String,
    value: String,
}

fn corrupt<E>(_: E) -> StorageError {
    StorageError::Corrupt(UNREADABLE_APPROVAL.to_owned())
}

fn decision(model: &approval::Model) -> Result<Decision, StorageError> {
    match (model.decided_by, model.decided_at) {
        (Some(decided_by), Some(decided_at)) => Ok(Decision {
            decided_by,
            decided_at: decided_at.with_timezone(&Utc),
        }),
        _ => Err(corrupt(())),
    }
}

fn state(model: &approval::Model) -> Result<ApprovalState, StorageError> {
    Ok(match model.status.parse().map_err(corrupt)? {
        ApprovalStatus::Pending => ApprovalState::Pending,
        ApprovalStatus::Approved => ApprovalState::Approved {
            decision: decision(model)?,
            executed_at: model.executed_at.map(|at| at.with_timezone(&Utc)),
        },
        ApprovalStatus::Rejected => ApprovalState::Rejected {
            decision: decision(model)?,
        },
    })
}

fn details(value: Json) -> Result<Vec<Detail>, StorageError> {
    let stored: Vec<StoredDetail> = serde_json::from_value(value).map_err(corrupt)?;
    Ok(stored
        .into_iter()
        .map(|detail| Detail {
            label: detail.label,
            value: detail.value,
        })
        .collect())
}

pub fn to_record(
    model: approval::Model,
    decided_by_name: Option<String>,
) -> Result<ApprovalRecord, StorageError> {
    let state = state(&model)?;
    let action = decode_action(&model.kind, model.payload)?;
    Ok(ApprovalRecord {
        approval: Approval::restore(
            model.id,
            model.business_id,
            action,
            model.requested_at.with_timezone(&Utc),
            state,
        ),
        summary: ActionSummary {
            title: model.title,
            description: model.description,
            details: details(model.details)?,
        },
        decided_by_name,
    })
}

pub fn to_active_model(record: &ApprovalRecord) -> Result<approval::ActiveModel, StorageError> {
    let approval = &record.approval;
    let decision = approval.state().decision();
    let details: Vec<StoredDetail> = record
        .summary
        .details
        .iter()
        .map(|detail| StoredDetail {
            label: detail.label.clone(),
            value: detail.value.clone(),
        })
        .collect();
    Ok(approval::ActiveModel {
        id: Set(approval.id()),
        business_id: Set(approval.business_id()),
        kind: Set(approval.action().kind().as_str().to_owned()),
        payload: Set(encode_action(approval.action())),
        title: Set(record.summary.title.clone()),
        description: Set(record.summary.description.clone()),
        details: Set(serde_json::to_value(details).map_err(corrupt)?),
        status: Set(approval.status().as_str().to_owned()),
        requested_at: Set(approval.requested_at().fixed_offset()),
        decided_by: Set(decision.map(|d| d.decided_by)),
        decided_at: Set(decision.map(|d| d.decided_at.fixed_offset())),
        executed_at: Set(approval.state().executed_at().map(|at| at.fixed_offset())),
    })
}
