use std::sync::Arc;

use pandu_domain::conversation::PlanRow;
use pandu_domain::production::{PriorityLine, ProductionNote};
use serde_json::{Value, json};

use super::schema::declaration;
use crate::approval::card_text::decimal;
use crate::assistant::kitchen_phrases::priority_answer;
use crate::assistant::kitchen_queries::KitchenQueries;
use crate::assistant::model::ToolDeclaration;
use crate::assistant::tool::{Tool, ToolAccess, ToolContext, ToolFuture, ToolOutput};
use crate::assistant::tool_error::ToolError;
use crate::production::PriorityReport;

const LISTED: usize = 10;
const DESCRIPTION: &str = "Menghitung urutan prioritas produksi menu dan jumlah yang perlu dibuat untuk hari berikutnya, dari penjualan 30 hari terakhir, stok, dan masa simpan.";

fn one_decimal(value: f64) -> f64 {
    (value * 10.0).round() / 10.0
}

fn row(line: &PriorityLine) -> PlanRow {
    PlanRow {
        name: line.name.clone(),
        unit: line.unit,
        stock: line.stock,
        daily_sales: one_decimal(line.daily_sales),
        quantity: line.quantity,
    }
}

fn entry(line: &PriorityLine) -> Value {
    json!({
        "urutan": line.rank,
        "menu": line.name,
        "skor": (line.score * 100.0).round() / 100.0,
        "jumlah_dibuat": line.quantity,
        "satuan": line.unit.as_str(),
        "stok": line.stock,
        "laku_per_hari": one_decimal(line.daily_sales),
        "catatan": line.note.as_ref().map(ProductionNote::text),
    })
}

fn leader(report: &PriorityReport) -> String {
    report.items.first().map_or_else(
        || "Belum ada menu".to_owned(),
        |best| format!("Tertinggi {}, {}", best.name, decimal(best.score, 2)),
    )
}

pub struct ProductionPriority {
    kitchen: Arc<dyn KitchenQueries>,
}

impl ProductionPriority {
    #[must_use]
    pub fn new(kitchen: Arc<dyn KitchenQueries>) -> Self {
        Self { kitchen }
    }

    async fn compute(&self, context: &ToolContext) -> Result<ToolOutput, ToolError> {
        let owner = context.owner.ok_or(ToolError::NotAllowed)?;
        let report = self.kitchen.priority(&owner).await?;
        Ok(ToolOutput {
            data: json!({
                "tanggal_rencana": report.plan_date,
                "baris_penjualan": report.sales_rows,
                "jumlah_menu": report.items.len(),
                "total_dibuat": report.total_quantity(),
                "menu": report.items.iter().take(LISTED).map(entry).collect::<Vec<_>>(),
            }),
            detail: leader(&report),
            answer: priority_answer(&report),
            production: report.items.iter().map(row).collect(),
            ..ToolOutput::default()
        })
    }
}

impl Tool for ProductionPriority {
    fn declaration(&self) -> ToolDeclaration {
        declaration("compute_production_priority", DESCRIPTION, &json!({}), &[])
    }

    fn access(&self) -> ToolAccess {
        ToolAccess::Owner
    }

    fn title(&self, _args: &Value) -> String {
        "Mengurutkan menu".to_owned()
    }

    fn run<'a>(&'a self, context: &'a ToolContext, _args: &'a Value) -> ToolFuture<'a> {
        Box::pin(self.compute(context))
    }
}
