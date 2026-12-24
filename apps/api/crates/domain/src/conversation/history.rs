use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::answer_mode::AnswerMode;
use super::map_effect::MapEffect;
use super::plan_row::PlanRow;
use super::turn::StoredStep;
use crate::approval::ApprovalRecord;

pub const CONVERSATION_LIST_LIMIT: u64 = 20;
pub const CONVERSATION_TURN_LIMIT: u64 = 50;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConversationSummary {
    pub id: Uuid,
    pub title: String,
    pub waiting: bool,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StoredTurn {
    pub id: Uuid,
    pub question: String,
    pub answer: String,
    pub mode: AnswerMode,
    pub steps: Vec<StoredStep>,
    pub map: Option<MapEffect>,
    pub production: Vec<PlanRow>,
    pub approvals: Vec<ApprovalRecord>,
    pub created_at: DateTime<Utc>,
}
