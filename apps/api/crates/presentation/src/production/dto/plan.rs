use chrono::{DateTime, NaiveDate, Utc};
use pandu_domain::production::ProductionPlan;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PlanItemResponse {
    pub menu_item_id: Uuid,
    #[schema(example = "Cappuccino")]
    pub name: String,
    #[schema(example = "gelas")]
    pub unit: String,
    #[schema(example = 32)]
    pub quantity: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PlanResponse {
    pub id: Uuid,
    #[schema(example = "2026-12-17")]
    pub plan_date: NaiveDate,
    pub approved_at: DateTime<Utc>,
    pub items: Vec<PlanItemResponse>,
    #[schema(example = 118)]
    pub total_quantity: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct PlanEnvelope {
    #[schema(nullable = true)]
    pub data: Option<PlanResponse>,
}

impl From<&ProductionPlan> for PlanResponse {
    fn from(plan: &ProductionPlan) -> Self {
        Self {
            id: plan.id,
            plan_date: plan.plan_date,
            approved_at: plan.approved_at,
            items: plan
                .lines
                .iter()
                .map(|line| PlanItemResponse {
                    menu_item_id: line.menu_item_id,
                    name: line.name.clone(),
                    unit: line.unit.as_str().to_owned(),
                    quantity: line.quantity,
                })
                .collect(),
            total_quantity: plan.total_quantity(),
        }
    }
}
