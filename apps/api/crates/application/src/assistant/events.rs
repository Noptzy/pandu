use pandu_domain::conversation::{AnswerMode, PlanRow, StepStatus};
use uuid::Uuid;

use crate::approval::ApprovalView;

pub use pandu_domain::conversation::{MapEffect, MapMode};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanStep {
    pub id: String,
    pub title: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignInPrompt {
    pub title: String,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AssistantEvent {
    Conversation(Uuid),
    Plan(Vec<PlanStep>),
    Step {
        id: String,
        status: StepStatus,
        detail: String,
        map: Option<MapEffect>,
    },
    Production(Vec<PlanRow>),
    Approval(ApprovalView),
    SignIn(SignInPrompt),
    Answer {
        text: String,
        mode: AnswerMode,
    },
    Error(String),
}
