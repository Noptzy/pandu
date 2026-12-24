use pandu_application::area::AreaComparison;
use serde::Serialize;
use utoipa::ToSchema;

use super::detail::AreaDetailResponse;
use super::factor::FactorHighlight;
use super::profile::ProfileCode;
use crate::problem::ApiError;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ComparisonWinner {
    #[schema(example = 1, minimum = 0)]
    pub id: i16,
    #[schema(example = "Coblong")]
    pub name: String,
    #[schema(example = 54, minimum = 0, maximum = 100)]
    pub score: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct ComparisonResponse {
    pub profile: ProfileCode,
    pub areas: Vec<AreaDetailResponse>,
    pub winner: ComparisonWinner,
    pub strongest: FactorHighlight,
    pub weakest: FactorHighlight,
    #[schema(
        example = "Coblong unggul dengan skor 54. Paling kuat di penarik keramaian (100), paling lemah di persaingan (10)."
    )]
    pub summary: String,
}

impl TryFrom<&AreaComparison> for ComparisonResponse {
    type Error = ApiError;

    fn try_from(result: &AreaComparison) -> Result<Self, Self::Error> {
        let winner = result
            .areas
            .get(result.comparison.winner_index)
            .ok_or_else(|| {
                tracing::error!(
                    index = result.comparison.winner_index,
                    "comparison winner is outside the compared areas"
                );
                ApiError::Internal
            })?;
        Ok(Self {
            profile: result.profile.into(),
            areas: result.areas.iter().map(AreaDetailResponse::from).collect(),
            winner: ComparisonWinner {
                id: winner.summary.id,
                name: result.comparison.winner_name.clone(),
                score: result.comparison.winner_score,
            },
            strongest: result.comparison.strongest.into(),
            weakest: result.comparison.weakest.into(),
            summary: result.comparison.summary.clone(),
        })
    }
}
