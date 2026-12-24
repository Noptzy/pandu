pub mod approval_request;
pub mod check_stock;
pub mod compare_areas;
pub mod delete_duplicate_sales;
pub mod explain_area;
pub mod find_areas;
pub mod production_priority;
pub mod production_tools;
pub mod read_sales;
pub mod save_production_plan;
pub mod save_watchlist;
pub mod schema;
pub mod score_areas;

use std::sync::Arc;

pub use check_stock::CheckStock;
pub use compare_areas::CompareAreas;
pub use delete_duplicate_sales::DeleteDuplicateSales;
pub use explain_area::ExplainArea;
pub use find_areas::FindAreas;
pub use production_priority::ProductionPriority;
pub use production_tools::production_tools;
pub use read_sales::ReadSales;
pub use save_production_plan::SaveProductionPlan;
pub use save_watchlist::SaveWatchlist;
pub use score_areas::ScoreAreas;

use super::approval_gate::ApprovalGate;
use super::area_queries::AreaQueries;
use super::registry::ToolRegistry;

#[must_use]
pub fn location_tools(queries: &Arc<dyn AreaQueries>, gate: Arc<dyn ApprovalGate>) -> ToolRegistry {
    ToolRegistry::default()
        .with(FindAreas::new(Arc::clone(queries)))
        .with(ScoreAreas::new(Arc::clone(queries)))
        .with(CompareAreas::new(Arc::clone(queries)))
        .with(ExplainArea::new(Arc::clone(queries)))
        .with(SaveWatchlist::new(Arc::clone(queries), gate))
}
