use std::sync::Arc;

use super::{CheckStock, DeleteDuplicateSales, ProductionPriority, ReadSales, SaveProductionPlan};
use crate::assistant::approval_gate::ApprovalGate;
use crate::assistant::kitchen_queries::KitchenQueries;
use crate::assistant::registry::ToolRegistry;

#[must_use]
pub fn production_tools(
    registry: ToolRegistry,
    kitchen: &Arc<dyn KitchenQueries>,
    gate: &Arc<dyn ApprovalGate>,
) -> ToolRegistry {
    registry
        .with(ReadSales::new(Arc::clone(kitchen)))
        .with(ProductionPriority::new(Arc::clone(kitchen)))
        .with(CheckStock::new(Arc::clone(kitchen)))
        .with(SaveProductionPlan::new(
            Arc::clone(kitchen),
            Arc::clone(gate),
        ))
        .with(DeleteDuplicateSales::new(
            Arc::clone(kitchen),
            Arc::clone(gate),
        ))
}
