use pandu_application::area::FactorBreakdown;
use pandu_domain::area::{FactorKey, FactorReading};
use serde::Serialize;
use utoipa::ToSchema;

const HUNDREDTHS_PER_POINT: f64 = 100.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum FactorName {
    Demand,
    Fit,
    Purchasing,
    Competition,
    Access,
    Attractors,
}

impl From<FactorKey> for FactorName {
    fn from(key: FactorKey) -> Self {
        match key {
            FactorKey::Demand => Self::Demand,
            FactorKey::Fit => Self::Fit,
            FactorKey::Purchasing => Self::Purchasing,
            FactorKey::Competition => Self::Competition,
            FactorKey::Access => Self::Access,
            FactorKey::Attractors => Self::Attractors,
        }
    }
}

const fn label(key: FactorKey) -> &'static str {
    match key {
        FactorKey::Demand => "Permintaan",
        FactorKey::Fit => "Kecocokan pelanggan",
        FactorKey::Purchasing => "Daya beli",
        FactorKey::Competition => "Persaingan",
        FactorKey::Access => "Akses",
        FactorKey::Attractors => "Penarik keramaian",
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct FactorResponse {
    pub key: FactorName,
    #[schema(example = "D")]
    pub code: &'static str,
    #[schema(example = "Permintaan")]
    pub label: &'static str,
    #[schema(example = 93, minimum = 0, maximum = 100)]
    pub value: u8,
    #[schema(example = 20, minimum = 0, maximum = 100)]
    pub weight: u32,
    #[schema(example = 18.62)]
    pub contribution: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct FactorHighlight {
    pub key: FactorName,
    #[schema(example = "G")]
    pub code: &'static str,
    #[schema(example = "Penarik keramaian")]
    pub label: &'static str,
    #[schema(example = 100, minimum = 0, maximum = 100)]
    pub value: u8,
}

impl From<&FactorBreakdown> for FactorResponse {
    fn from(factor: &FactorBreakdown) -> Self {
        Self {
            key: factor.key.into(),
            code: factor.key.code(),
            label: label(factor.key),
            value: factor.value,
            weight: factor.weight,
            contribution: f64::from(factor.contribution_hundredths) / HUNDREDTHS_PER_POINT,
        }
    }
}

impl From<FactorReading> for FactorHighlight {
    fn from(reading: FactorReading) -> Self {
        Self {
            key: reading.key.into(),
            code: reading.key.code(),
            label: label(reading.key),
            value: reading.value,
        }
    }
}
