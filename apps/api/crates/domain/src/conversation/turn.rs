use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::answer_mode::AnswerMode;
use super::map_effect::MapEffect;
use super::plan_row::PlanRow;
use super::step_status::StepStatus;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredStep {
    pub title: String,
    pub status: StepStatus,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NewTurn {
    pub id: Uuid,
    pub conversation_id: Uuid,
    pub question: String,
    pub answer: String,
    pub mode: AnswerMode,
    pub steps: Vec<StoredStep>,
    pub map: Option<MapEffect>,
    pub production: Vec<PlanRow>,
    pub approvals: Vec<Uuid>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PastTurn {
    pub question: String,
    pub answer: String,
}
