use chrono::{DateTime, NaiveDate, Utc};
use uuid::Uuid;

use crate::approval::action::ProductionLine;
use crate::menu::{MenuItem, Unit};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanLine {
    pub menu_item_id: Uuid,
    pub name: String,
    pub unit: Unit,
    pub quantity: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProductionPlan {
    pub id: Uuid,
    pub business_id: Uuid,
    pub plan_date: NaiveDate,
    pub approved_at: DateTime<Utc>,
    pub lines: Vec<PlanLine>,
}

impl ProductionPlan {
    #[must_use]
    pub fn total_quantity(&self) -> u64 {
        self.lines.iter().map(|line| u64::from(line.quantity)).sum()
    }
}

#[must_use]
pub fn plan_lines(menu: &[MenuItem], requested: &[ProductionLine]) -> Vec<PlanLine> {
    requested
        .iter()
        .filter_map(|line| {
            menu.iter()
                .find(|item| item.id == line.menu_item_id)
                .map(|item| PlanLine {
                    menu_item_id: item.id,
                    name: item.fields.name.clone(),
                    unit: item.fields.unit,
                    quantity: line.quantity,
                })
        })
        .collect()
}
