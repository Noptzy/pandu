use crate::menu::Unit;

#[derive(Debug, Clone, PartialEq)]
pub struct PlanRow {
    pub name: String,
    pub unit: Unit,
    pub stock: u32,
    pub daily_sales: f64,
    pub quantity: u32,
}
