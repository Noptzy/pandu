use std::sync::Arc;

use serde_json::{Value, json};

use super::approval_request::{ask_once, nothing_to_ask, waiting};
use super::schema::declaration;
use crate::approval::ApprovalView;
use crate::approval::card_text::day_label;
use crate::assistant::approval_gate::ApprovalGate;
use crate::assistant::kitchen_phrases::{amount, priority_answer};
use crate::assistant::kitchen_queries::KitchenQueries;
use crate::assistant::model::ToolDeclaration;
use crate::assistant::tool::{Tool, ToolAccess, ToolContext, ToolFuture, ToolOutput};
use crate::assistant::tool_error::ToolError;
use crate::production::{PriorityReport, draft_plan};

const DESCRIPTION: &str = "Meminta persetujuan pemilik untuk menyimpan rencana produksi sesuai hasil hitungan terbaru. Alat ini TIDAK menyimpan apa pun: hanya membuat permintaan yang harus disetujui pemilik.";

fn same_plan(view: &ApprovalView, report: &PriorityReport) -> bool {
    let shows = |label: &str, value: &str| {
        view.details
            .iter()
            .any(|detail| detail.label == label && detail.value == value)
    };
    let title = format!("Pakai rencana produksi {}", day_label(report.plan_date));
    view.title == title
        && shows("Total", &format!("{} porsi", report.total_quantity()))
        && report
            .items
            .iter()
            .filter(|line| line.quantity > 0)
            .all(|line| shows(&line.name, &amount(line)))
}

pub struct SaveProductionPlan {
    kitchen: Arc<dyn KitchenQueries>,
    gate: Arc<dyn ApprovalGate>,
}

impl SaveProductionPlan {
    #[must_use]
    pub fn new(kitchen: Arc<dyn KitchenQueries>, gate: Arc<dyn ApprovalGate>) -> Self {
        Self { kitchen, gate }
    }

    async fn ask(&self, context: &ToolContext) -> Result<ToolOutput, ToolError> {
        let owner = context.owner.ok_or(ToolError::NotAllowed)?;
        let report = self.kitchen.priority(&owner).await?;
        let Ok(action) = draft_plan(&report) else {
            return Ok(nothing_to_ask(&priority_answer(&report)));
        };
        let view = ask_once(self.gate.as_ref(), &owner, action, |view| {
            same_plan(view, &report)
        })
        .await?;
        let answer = format!(
            "Aku sudah menyiapkan permintaan untuk menyimpan rencana produksi {}. Belum ada yang disimpan sampai kamu menekan Pakai rencana.",
            day_label(report.plan_date)
        );
        Ok(waiting(view, answer))
    }
}

impl Tool for SaveProductionPlan {
    fn declaration(&self) -> ToolDeclaration {
        declaration("save_production_plan", DESCRIPTION, &json!({}), &[])
    }

    fn access(&self) -> ToolAccess {
        ToolAccess::Owner
    }

    fn title(&self, _args: &Value) -> String {
        "Meminta izinmu".to_owned()
    }

    fn run<'a>(&'a self, context: &'a ToolContext, _args: &'a Value) -> ToolFuture<'a> {
        Box::pin(self.ask(context))
    }
}
