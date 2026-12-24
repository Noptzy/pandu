use chrono::NaiveDate;
use pandu_domain::production::{PriorityLine, WeightSetting};

#[derive(Debug, Clone, PartialEq)]
pub struct PriorityReport {
    pub plan_date: NaiveDate,
    pub setting: WeightSetting,
    pub sales_rows: u64,
    pub items: Vec<PriorityLine>,
}

impl PriorityReport {
    #[must_use]
    pub fn total_quantity(&self) -> u64 {
        self.items.iter().map(|line| u64::from(line.quantity)).sum()
    }
}
