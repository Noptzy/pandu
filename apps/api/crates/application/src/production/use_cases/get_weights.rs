use pandu_domain::production::{ProductionRepository, WeightSetting};

use crate::auth::owner::AuthenticatedOwner;
use crate::production::error::ProductionError;

pub struct GetWeightsUseCase<R> {
    production: R,
}

impl<R: ProductionRepository> GetWeightsUseCase<R> {
    pub const fn new(production: R) -> Self {
        Self { production }
    }

    pub async fn execute(
        &self,
        owner: &AuthenticatedOwner,
    ) -> Result<WeightSetting, ProductionError> {
        Ok(self
            .production
            .find_weights(owner.business_id)
            .await?
            .unwrap_or_default())
    }
}
