use chrono::{DateTime, Utc};
use pandu_application::approval::ApprovalView;
use pandu_domain::conversation::{
    ConversationSummary, MapEffect, MapMode, PlanRow, StoredStep, StoredTurn,
};
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::approval::dto::ApprovalResponse;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ConversationResponse {
    pub id: Uuid,
    #[schema(example = "Bandingkan Coblong, Lengkong, dan Sukajadi untuk kedai kopi")]
    pub title: String,
    pub waiting: bool,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ConversationListEnvelope {
    pub data: Vec<ConversationResponse>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct TurnStepResponse {
    #[schema(example = "Membandingkan hasilnya")]
    pub title: String,
    #[schema(example = "done")]
    pub status: String,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct TurnMapResponse {
    #[schema(nullable = true, example = "kopi")]
    pub mode: Option<String>,
    #[schema(nullable = true)]
    pub select: Option<i16>,
    pub compare: Vec<i16>,
}

#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct TurnMenuResponse {
    #[schema(example = "Es Kopi Susu")]
    pub name: String,
    #[schema(example = "gelas")]
    pub unit: String,
    pub stock: u32,
    pub daily_sales: f64,
    pub quantity: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct TurnResponse {
    pub id: Uuid,
    pub question: String,
    pub answer: String,
    #[schema(example = "local")]
    pub mode: String,
    pub steps: Vec<TurnStepResponse>,
    #[schema(nullable = true)]
    pub map: Option<TurnMapResponse>,
    pub production: Vec<TurnMenuResponse>,
    pub approvals: Vec<ApprovalResponse>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct ConversationTurnsEnvelope {
    pub data: Vec<TurnResponse>,
}

impl From<ConversationSummary> for ConversationResponse {
    fn from(summary: ConversationSummary) -> Self {
        Self {
            id: summary.id,
            title: summary.title,
            waiting: summary.waiting,
            updated_at: summary.updated_at,
        }
    }
}

impl From<StoredStep> for TurnStepResponse {
    fn from(step: StoredStep) -> Self {
        Self {
            title: step.title,
            status: step.status.as_str().to_owned(),
            detail: step.detail,
        }
    }
}

impl From<&MapEffect> for TurnMapResponse {
    fn from(effect: &MapEffect) -> Self {
        Self {
            mode: effect.mode.map(MapMode::as_str).map(str::to_owned),
            select: effect.select,
            compare: effect.compare.clone(),
        }
    }
}

impl From<&PlanRow> for TurnMenuResponse {
    fn from(row: &PlanRow) -> Self {
        Self {
            name: row.name.clone(),
            unit: row.unit.as_str().to_owned(),
            stock: row.stock,
            daily_sales: row.daily_sales,
            quantity: row.quantity,
        }
    }
}

impl From<StoredTurn> for TurnResponse {
    fn from(turn: StoredTurn) -> Self {
        let approvals = turn
            .approvals
            .iter()
            .map(|record| ApprovalResponse::from(&ApprovalView::new(record)))
            .collect();
        Self {
            id: turn.id,
            question: turn.question,
            answer: turn.answer,
            mode: turn.mode.as_str().to_owned(),
            steps: turn.steps.into_iter().map(TurnStepResponse::from).collect(),
            map: turn.map.as_ref().map(TurnMapResponse::from),
            production: turn.production.iter().map(TurnMenuResponse::from).collect(),
            approvals,
            created_at: turn.created_at,
        }
    }
}
