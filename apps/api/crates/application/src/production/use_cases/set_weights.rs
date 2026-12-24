use pandu_domain::ports::Clock;
use pandu_domain::production::{
    CRITERIA_COUNT, CUSTOM_CHOICE, Criterion, Preset, ProductionRepository, WeightSetting, Weights,
};

use crate::auth::owner::AuthenticatedOwner;
use crate::production::error::ProductionError;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WeightsInput {
    pub preset: Option<String>,
    pub weights: Option<[Option<i64>; CRITERIA_COUNT]>,
}

pub struct SetWeightsUseCase<R, C> {
    production: R,
    clock: C,
}

fn custom(values: [Option<i64>; CRITERIA_COUNT]) -> Result<WeightSetting, ProductionError> {
    let mut complete = [0; CRITERIA_COUNT];
    for criterion in Criterion::ALL {
        complete[criterion.index()] =
            values[criterion.index()].ok_or(ProductionError::MissingWeight(criterion))?;
    }
    Ok(WeightSetting::Custom(Weights::new(complete)?))
}

fn setting_of(input: &WeightsInput) -> Result<WeightSetting, ProductionError> {
    match (input.preset.as_deref(), input.weights) {
        (None | Some(CUSTOM_CHOICE), Some(values)) => custom(values),
        (Some(CUSTOM_CHOICE) | None, None) | (Some(_), Some(_)) => Err(ProductionError::Selection),
        (Some(code), None) => code
            .parse::<Preset>()
            .map(WeightSetting::Preset)
            .map_err(|_| ProductionError::UnknownPreset),
    }
}

impl<R: ProductionRepository, C: Clock> SetWeightsUseCase<R, C> {
    pub const fn new(production: R, clock: C) -> Self {
        Self { production, clock }
    }

    pub async fn execute(
        &self,
        owner: &AuthenticatedOwner,
        input: WeightsInput,
    ) -> Result<WeightSetting, ProductionError> {
        let setting = setting_of(&input)?;
        self.production
            .save_weights(owner.business_id, &setting, self.clock.now())
            .await?;
        Ok(setting)
    }
}
