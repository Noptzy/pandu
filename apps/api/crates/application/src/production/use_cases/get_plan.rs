use pandu_domain::production::{ProductionPlan, ProductionRepository};

use crate::auth::owner::AuthenticatedOwner;
use crate::production::error::ProductionError;

pub struct GetPlanUseCase<R> {
    production: R,
}

impl<R: ProductionRepository> GetPlanUseCase<R> {
    pub const fn new(production: R) -> Self {
        Self { production }
    }

    pub async fn execute(
        &self,
        owner: &AuthenticatedOwner,
    ) -> Result<Option<ProductionPlan>, ProductionError> {
        Ok(self.production.latest_plan(owner.business_id).await?)
    }
}
