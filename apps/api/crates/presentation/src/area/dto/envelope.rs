use serde::Serialize;
use utoipa::ToSchema;

use super::comparison::ComparisonResponse;
use super::detail::AreaDetailResponse;
use super::summary::AreaSummaryResponse;

#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct AreaListEnvelope {
    pub data: Vec<AreaSummaryResponse>,
}

#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct AreaDetailEnvelope {
    pub data: AreaDetailResponse,
}

#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct ComparisonEnvelope {
    pub data: ComparisonResponse,
}
