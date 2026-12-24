use pandu_domain::business::{BusinessRepository, BusinessWriteError};
use pandu_domain::ports::Clock;

use crate::auth::owner::AuthenticatedOwner;
use crate::business::answers::Answers;
use crate::business::commands::UpdateBusinessCommand;
use crate::business::error::{BusinessError, InvalidAnswer};
use crate::business::views::BusinessView;

pub struct UpdateBusinessUseCase<B, C> {
    businesses: B,
    clock: C,
}

impl<B: BusinessRepository, C: Clock> UpdateBusinessUseCase<B, C> {
    pub const fn new(businesses: B, clock: C) -> Self {
        Self { businesses, clock }
    }

    pub async fn execute(
        &self,
        owner: &AuthenticatedOwner,
        command: UpdateBusinessCommand,
    ) -> Result<BusinessView, BusinessError> {
        let answers = Answers::parse(&command)?;
        let mut business = self
            .businesses
            .find_by_owner(owner.user_id)
            .await?
            .ok_or(BusinessError::NotFound)?;
        if business.id() != owner.business_id {
            return Err(BusinessError::Forbidden);
        }
        let now = self.clock.now();
        business.rename(answers.name, now);
        business.update_profile(answers.profile, now);
        self.businesses
            .update(&business)
            .await
            .map_err(|error| match error {
                BusinessWriteError::UnknownArea => {
                    BusinessError::InvalidInput(vec![InvalidAnswer::UnknownArea])
                }
                BusinessWriteError::Missing => BusinessError::NotFound,
                BusinessWriteError::Storage(storage) => BusinessError::Infrastructure(storage),
            })?;
        Ok(BusinessView::new(&business))
    }
}
