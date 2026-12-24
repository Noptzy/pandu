use pandu_domain::conversation::{StepStatus, StoredStep};
use serde_json::Value;

use super::events::{AssistantEvent, MapEffect, PlanStep};
use super::gathered::Gathered;
use super::model::ToolDeclaration;
use super::registry::ToolRegistry;
use super::sink::EventSink;
use super::tool::{ToolContext, ToolOutput};
use super::tool_error::ToolError;

const WRITE_TOOLS: [&str; 3] = [
    "save_watchlist",
    "save_production_plan",
    "delete_duplicate_sales",
];
const SKIPPED: &str = "Tidak dijalankan";

#[derive(Debug)]
struct Step {
    title: String,
    outcome: Option<(StepStatus, String)>,
}

pub struct StepRunner<'a> {
    sink: &'a dyn EventSink,
    tools: &'a ToolRegistry,
    context: ToolContext,
    steps: Vec<Step>,
    gathered: Gathered,
    tried_to_save: bool,
}

fn step_id(index: usize) -> String {
    format!("s{}", index + 1)
}

impl<'a> StepRunner<'a> {
    pub fn new(sink: &'a dyn EventSink, tools: &'a ToolRegistry, context: ToolContext) -> Self {
        Self {
            sink,
            tools,
            context,
            steps: Vec::new(),
            gathered: Gathered::default(),
            tried_to_save: false,
        }
    }

    #[must_use]
    pub const fn is_owner(&self) -> bool {
        self.context.owner.is_some()
    }

    #[must_use]
    pub fn declarations(&self) -> Vec<ToolDeclaration> {
        self.tools.declarations(&self.context)
    }

    #[must_use]
    pub fn title(&self, name: &str, args: &Value) -> String {
        self.tools.title(name, args)
    }

    #[must_use]
    pub const fn gathered(&self) -> &Gathered {
        &self.gathered
    }

    #[must_use]
    pub const fn tried_to_save(&self) -> bool {
        self.tried_to_save
    }

    #[must_use]
    pub fn stored(&self) -> Vec<StoredStep> {
        self.steps
            .iter()
            .filter_map(|step| {
                step.outcome.as_ref().map(|(status, detail)| StoredStep {
                    title: step.title.clone(),
                    status: *status,
                    detail: detail.clone(),
                })
            })
            .collect()
    }

    pub async fn declare(&mut self, titles: Vec<String>) -> usize {
        let first = self.steps.len();
        self.steps.extend(titles.into_iter().map(|title| Step {
            title,
            outcome: None,
        }));
        let plan = self
            .steps
            .iter()
            .enumerate()
            .map(|(index, step)| PlanStep {
                id: step_id(index),
                title: step.title.clone(),
            })
            .collect();
        self.sink.emit(AssistantEvent::Plan(plan)).await;
        for (index, step) in self.steps.iter().enumerate() {
            if let Some((status, detail)) = &step.outcome {
                self.emit(index, *status, detail.clone(), None).await;
            }
        }
        first
    }

    async fn emit(&self, index: usize, status: StepStatus, detail: String, map: Option<MapEffect>) {
        self.sink
            .emit(AssistantEvent::Step {
                id: step_id(index),
                status,
                detail,
                map,
            })
            .await;
    }

    async fn finish(
        &mut self,
        index: usize,
        status: StepStatus,
        detail: String,
        map: Option<MapEffect>,
    ) {
        if let Some(step) = self.steps.get_mut(index) {
            step.outcome = Some((status, detail.clone()));
        }
        if let Some(effect) = &map {
            self.gathered.show(effect);
        }
        self.emit(index, status, detail, map).await;
    }

    pub async fn note(&mut self, index: usize, detail: String, map: Option<MapEffect>) {
        self.emit(index, StepStatus::Running, String::new(), None)
            .await;
        self.finish(index, StepStatus::Done, detail, map).await;
    }

    pub async fn call(
        &mut self,
        index: usize,
        name: &str,
        args: &Value,
        shown: Option<&str>,
    ) -> Result<ToolOutput, ToolError> {
        self.emit(index, StepStatus::Running, String::new(), None)
            .await;
        self.tried_to_save |= WRITE_TOOLS.contains(&name);
        match self.tools.run(name, &self.context, args).await {
            Ok(output) => {
                self.gathered.absorb(&output);
                let detail = shown.map_or_else(|| output.detail.clone(), str::to_owned);
                self.finish(index, StepStatus::Done, detail, output.map.clone())
                    .await;
                Ok(output)
            }
            Err(error) => {
                self.finish(index, StepStatus::Failed, error.to_string(), None)
                    .await;
                Err(error)
            }
        }
    }

    pub async fn abandon(&mut self) {
        for index in 0..self.steps.len() {
            if self.steps[index].outcome.is_none() {
                self.finish(index, StepStatus::Failed, SKIPPED.to_owned(), None)
                    .await;
            }
        }
    }
}
