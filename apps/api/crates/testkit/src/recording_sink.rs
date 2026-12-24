use std::sync::{Arc, Mutex};

use pandu_application::approval::ApprovalView;
use pandu_application::assistant::{AssistantEvent, EmitFuture, EventSink};
use pandu_domain::conversation::{AnswerMode, StepStatus};

#[derive(Clone, Default)]
pub struct RecordingSink {
    events: Arc<Mutex<Vec<AssistantEvent>>>,
}

impl RecordingSink {
    #[must_use]
    pub fn events(&self) -> Vec<AssistantEvent> {
        self.events.lock().expect("events lock").clone()
    }

    #[must_use]
    pub fn kinds(&self) -> Vec<&'static str> {
        self.events()
            .iter()
            .map(|event| match event {
                AssistantEvent::Conversation(_) => "conversation",
                AssistantEvent::Plan(_) => "plan",
                AssistantEvent::Step { .. } => "step",
                AssistantEvent::Production(_) => "production",
                AssistantEvent::Approval(_) => "approval",
                AssistantEvent::SignIn(_) => "signin",
                AssistantEvent::Answer { .. } => "answer",
                AssistantEvent::Error(_) => "error",
            })
            .collect()
    }

    #[must_use]
    pub fn answer(&self) -> Option<(String, AnswerMode)> {
        self.events().into_iter().find_map(|event| match event {
            AssistantEvent::Answer { text, mode } => Some((text, mode)),
            _ => None,
        })
    }

    #[must_use]
    pub fn titles(&self) -> Vec<String> {
        let plan = self
            .events()
            .into_iter()
            .rev()
            .find_map(|event| match event {
                AssistantEvent::Plan(steps) => Some(steps),
                _ => None,
            });
        plan.unwrap_or_default()
            .into_iter()
            .map(|step| step.title)
            .collect()
    }

    #[must_use]
    pub fn finished(&self) -> Vec<(String, StepStatus, String)> {
        let mut finished: Vec<(String, StepStatus, String)> = Vec::new();
        for event in self.events() {
            let AssistantEvent::Step {
                id, status, detail, ..
            } = event
            else {
                continue;
            };
            if status == StepStatus::Running {
                continue;
            }
            finished.retain(|(known, _, _)| *known != id);
            finished.push((id, status, detail));
        }
        finished
    }

    #[must_use]
    pub fn approvals(&self) -> Vec<ApprovalView> {
        self.events()
            .into_iter()
            .filter_map(|event| match event {
                AssistantEvent::Approval(view) => Some(view),
                _ => None,
            })
            .collect()
    }
}

impl EventSink for RecordingSink {
    fn emit(&self, event: AssistantEvent) -> EmitFuture<'_> {
        self.events.lock().expect("events lock").push(event);
        Box::pin(std::future::ready(()))
    }
}
