use chrono::NaiveDate;
use pandu_application::production::PriorityReport;
use pandu_domain::production::{Criterion, PERIOD_DAYS, PriorityLine, Weights};
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct ContributionResponse {
    #[schema(example = "jual")]
    pub criterion: String,
    #[schema(example = "Rata-rata penjualan")]
    pub label: String,
    #[schema(example = 35)]
    pub weight: u32,
    #[schema(example = 0.35)]
    pub contribution: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PriorityItemResponse {
    #[schema(example = 1)]
    pub rank: usize,
    pub menu_item_id: Uuid,
    #[schema(example = "Cappuccino")]
    pub name: String,
    #[schema(example = "gelas")]
    pub unit: String,
    #[schema(example = 0.83)]
    pub score: f64,
    pub contributions: Vec<ContributionResponse>,
    #[schema(example = 6)]
    pub stock: u32,
    #[schema(example = 34.0)]
    pub daily_sales: f64,
    #[schema(example = 32)]
    pub quantity: u32,
    #[schema(nullable = true)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PriorityResponse {
    #[schema(example = "2026-12-17")]
    pub plan_date: NaiveDate,
    #[schema(example = "terlaris")]
    pub preset: String,
    #[schema(example = 30)]
    pub period_days: u32,
    #[schema(example = 214)]
    pub sales_rows: u64,
    pub items: Vec<PriorityItemResponse>,
    #[schema(example = 118)]
    pub total_quantity: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct PriorityEnvelope {
    pub data: PriorityResponse,
}

fn item(line: &PriorityLine, weights: &Weights) -> PriorityItemResponse {
    PriorityItemResponse {
        rank: line.rank,
        menu_item_id: line.menu_item_id,
        name: line.name.clone(),
        unit: line.unit.as_str().to_owned(),
        score: line.score,
        contributions: Criterion::ALL
            .into_iter()
            .map(|criterion| ContributionResponse {
                criterion: criterion.code().to_owned(),
                label: criterion.label().to_owned(),
                weight: weights.get(criterion),
                contribution: line.contributions[criterion.index()],
            })
            .collect(),
        stock: line.stock,
        daily_sales: line.daily_sales,
        quantity: line.quantity,
        note: line.note.map(|note| note.text()),
    }
}

impl From<&PriorityReport> for PriorityResponse {
    fn from(report: &PriorityReport) -> Self {
        let weights = report.setting.weights();
        Self {
            plan_date: report.plan_date,
            preset: report.setting.code().to_owned(),
            period_days: PERIOD_DAYS,
            sales_rows: report.sales_rows,
            items: report
                .items
                .iter()
                .map(|line| item(line, &weights))
                .collect(),
            total_quantity: report.total_quantity(),
        }
    }
}
