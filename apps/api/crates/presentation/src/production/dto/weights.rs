use pandu_application::production::WeightsInput;
use pandu_domain::production::{Criterion, WeightSetting};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize, ToSchema)]
pub struct CriteriaWeights {
    #[schema(required = true, example = 35, minimum = 0, maximum = 100)]
    pub jual: Option<i64>,
    #[schema(required = true, example = 15, minimum = 0, maximum = 100)]
    pub margin: Option<i64>,
    #[schema(required = true, example = 20, minimum = 0, maximum = 100)]
    pub tumbuh: Option<i64>,
    #[schema(required = true, example = 15, minimum = 0, maximum = 100)]
    pub putar: Option<i64>,
    #[schema(required = true, example = 5, minimum = 0, maximum = 100)]
    pub biaya: Option<i64>,
    #[schema(required = true, example = 10, minimum = 0, maximum = 100)]
    pub basi: Option<i64>,
}

#[derive(Debug, Default, Deserialize, ToSchema)]
pub struct SetWeightsRequest {
    #[schema(example = "untung", pattern = "^(terlaris|untung|modal|custom)$")]
    pub preset: Option<String>,
    pub weights: Option<CriteriaWeights>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct WeightsResponse {
    #[schema(example = "terlaris")]
    pub preset: String,
    pub weights: CriteriaWeights,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct WeightsEnvelope {
    pub data: WeightsResponse,
}

impl From<SetWeightsRequest> for WeightsInput {
    fn from(request: SetWeightsRequest) -> Self {
        Self {
            preset: request.preset,
            weights: request.weights.map(|found| {
                [
                    found.jual,
                    found.margin,
                    found.tumbuh,
                    found.putar,
                    found.biaya,
                    found.basi,
                ]
            }),
        }
    }
}

impl From<&WeightSetting> for WeightsResponse {
    fn from(setting: &WeightSetting) -> Self {
        let weights = setting.weights();
        let share = |criterion: Criterion| Some(i64::from(weights.get(criterion)));
        Self {
            preset: setting.code().to_owned(),
            weights: CriteriaWeights {
                jual: share(Criterion::AverageSales),
                margin: share(Criterion::Margin),
                tumbuh: share(Criterion::Growth),
                putar: share(Criterion::StockTurnover),
                biaya: share(Criterion::ProductionCost),
                basi: share(Criterion::SpoilageRisk),
            },
        }
    }
}
