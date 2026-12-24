use pandu_application::area::AreaDetail;
use pandu_domain::area::FnbCounts;
use serde::Serialize;
use utoipa::ToSchema;

use super::factor::FactorResponse;
use super::summary::AreaSummaryResponse;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
pub struct FnbCountsResponse {
    #[schema(example = 29)]
    pub cafe: u32,
    #[schema(example = 45)]
    pub restaurant: u32,
    #[schema(example = 12)]
    pub snack: u32,
    #[schema(example = 86)]
    pub total: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AreaDetailResponse {
    #[serde(flatten)]
    pub summary: AreaSummaryResponse,
    #[schema(example = 133_548)]
    pub population: u32,
    #[schema(example = "Tinggi")]
    pub confidence: String,
    pub factors: Vec<FactorResponse>,
    #[schema(example = 37)]
    pub competitors: u32,
    #[schema(example = 28)]
    pub competitors_certain: u32,
    #[schema(example = 108_451)]
    pub potential_customers: u32,
    pub reasons: Vec<String>,
    pub risks: Vec<String>,
}

impl From<FnbCounts> for FnbCountsResponse {
    fn from(counts: FnbCounts) -> Self {
        Self {
            cafe: counts.cafe,
            restaurant: counts.restaurant,
            snack: counts.snack,
            total: counts.total(),
        }
    }
}

impl From<&AreaDetail> for AreaDetailResponse {
    fn from(detail: &AreaDetail) -> Self {
        Self {
            summary: AreaSummaryResponse::from(&detail.summary),
            population: detail.population,
            confidence: detail.confidence.clone(),
            factors: detail.factors.iter().map(FactorResponse::from).collect(),
            competitors: detail.competitors,
            competitors_certain: detail.competitors_certain,
            potential_customers: detail.potential_customers,
            reasons: detail.reasons.clone(),
            risks: detail.risks.clone(),
        }
    }
}
