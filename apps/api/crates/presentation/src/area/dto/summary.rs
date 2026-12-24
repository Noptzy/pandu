use pandu_application::area::AreaSummary;
use pandu_domain::area::density::AREA_SCALE;
use serde::Serialize;
use utoipa::ToSchema;

use super::detail::FnbCountsResponse;
use super::verdict::VerdictCode;

#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AreaSummaryResponse {
    #[schema(example = 15, minimum = 0)]
    pub id: i16,
    #[schema(example = "Kiaracondong")]
    pub name: String,
    #[schema(example = 70, minimum = 0, maximum = 100)]
    pub score: u8,
    #[schema(example = 1, minimum = 1, maximum = 30)]
    pub rank: u8,
    #[schema(example = 15, minimum = 0, maximum = 4)]
    pub score_class: u8,
    pub verdict: VerdictCode,
    #[schema(example = "Potensial")]
    pub verdict_label: &'static str,
    #[schema(example = 15)]
    pub density_per_km2: u64,
    #[schema(example = 19, minimum = 1, maximum = 30)]
    pub density_rank: u8,
    #[schema(example = 5.67)]
    pub area_km2: f64,
    pub counts: FnbCountsResponse,
}

fn square_kilometres(scaled: u64) -> f64 {
    f64::from(u32::try_from(scaled).unwrap_or(u32::MAX))
        / f64::from(u32::try_from(AREA_SCALE).unwrap_or(u32::MAX))
}

impl From<&AreaSummary> for AreaSummaryResponse {
    fn from(summary: &AreaSummary) -> Self {
        Self {
            id: summary.id,
            name: summary.name.clone(),
            score: summary.score,
            rank: summary.rank.get(),
            score_class: summary.rank.class(),
            verdict: summary.verdict.into(),
            verdict_label: summary.verdict.label(),
            density_per_km2: summary.density_per_km2,
            density_rank: summary.density_rank.get(),
            area_km2: square_kilometres(summary.area_km2_scaled),
            counts: summary.counts.into(),
        }
    }
}
