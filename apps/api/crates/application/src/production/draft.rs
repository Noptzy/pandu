use pandu_domain::approval::{ApprovalAction, ProductionLine};

use super::error::ProductionError;
use super::views::PriorityReport;

pub fn draft_plan(report: &PriorityReport) -> Result<ApprovalAction, ProductionError> {
    if report.items.is_empty() {
        return Err(ProductionError::NoMenu);
    }
    let lines: Vec<ProductionLine> = report
        .items
        .iter()
        .filter(|line| line.quantity > 0)
        .map(|line| ProductionLine {
            menu_item_id: line.menu_item_id,
            quantity: line.quantity,
        })
        .collect();
    if lines.is_empty() {
        return Err(ProductionError::NothingToProduce);
    }
    Ok(ApprovalAction::SaveProductionPlan {
        plan_date: report.plan_date,
        lines,
    })
}
