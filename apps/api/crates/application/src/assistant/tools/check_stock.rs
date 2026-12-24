use std::sync::Arc;

use pandu_domain::production::{PriorityLine, ProductionNote};
use serde_json::{Value, json};

use super::schema::declaration;
use crate::assistant::kitchen_phrases::{menu_answer, overstocked, stock_answer};
use crate::assistant::kitchen_queries::KitchenQueries;
use crate::assistant::model::ToolDeclaration;
use crate::assistant::tool::{Tool, ToolAccess, ToolContext, ToolFuture, ToolOutput};
use crate::assistant::tool_error::ToolError;
use crate::production::PriorityReport;

const LISTED: usize = 20;
const MENU_KEY: &str = "menu";
const DESCRIPTION: &str = "Memeriksa stok tiap menu dibanding laju penjualan: cukup untuk berapa hari, perlu dibuat lagi, atau terlalu banyak untuk masa simpannya.";

fn asked_about<'a>(args: &Value, report: &'a PriorityReport) -> Option<&'a PriorityLine> {
    let wanted = args.get(MENU_KEY)?.as_str()?.to_lowercase();
    if wanted.trim().is_empty() {
        return None;
    }
    report.items.iter().find(|line| {
        let name = line.name.to_lowercase();
        wanted.contains(&name) || name.contains(wanted.trim())
    })
}

fn checked(report: &PriorityReport) -> String {
    let risky = report.items.iter().find(|line| overstocked(line));
    match risky.and_then(|line| line.note.map(|note| (line, note))) {
        Some((line, note)) => format!("{}: {}", line.name, note.text()),
        None => format!("Stok {} menu diperiksa", report.items.len()),
    }
}

fn days_left(line: &PriorityLine) -> Option<f64> {
    (line.daily_sales > 0.0)
        .then(|| (f64::from(line.stock) / line.daily_sales * 10.0).round() / 10.0)
}

fn entry(line: &PriorityLine) -> Value {
    json!({
        "menu": line.name,
        "stok": line.stock,
        "satuan": line.unit.as_str(),
        "cukup_hari": days_left(line),
        "perlu_dibuat": line.quantity,
        "catatan": line.note.as_ref().map(ProductionNote::text),
    })
}

pub struct CheckStock {
    kitchen: Arc<dyn KitchenQueries>,
}

impl CheckStock {
    #[must_use]
    pub fn new(kitchen: Arc<dyn KitchenQueries>) -> Self {
        Self { kitchen }
    }

    async fn check(&self, context: &ToolContext, args: &Value) -> Result<ToolOutput, ToolError> {
        let owner = context.owner.ok_or(ToolError::NotAllowed)?;
        let report = self.kitchen.priority(&owner).await?;
        Ok(ToolOutput {
            data: json!({
                "jumlah_menu": report.items.len(),
                "menu": report.items.iter().take(LISTED).map(entry).collect::<Vec<_>>(),
            }),
            detail: checked(&report),
            answer: asked_about(args, &report).map_or_else(|| stock_answer(&report), menu_answer),
            ..ToolOutput::default()
        })
    }
}

impl Tool for CheckStock {
    fn declaration(&self) -> ToolDeclaration {
        declaration(
            "check_stock",
            DESCRIPTION,
            &json!({
                "menu": { "type": "string", "description": "Nama satu menu, bila pengguna menanyakan menu tertentu." },
            }),
            &[],
        )
    }

    fn access(&self) -> ToolAccess {
        ToolAccess::Owner
    }

    fn title(&self, _args: &Value) -> String {
        "Mengecek stok dan masa simpan".to_owned()
    }

    fn run<'a>(&'a self, context: &'a ToolContext, args: &'a Value) -> ToolFuture<'a> {
        Box::pin(self.check(context, args))
    }
}
