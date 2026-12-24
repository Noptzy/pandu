use pandu_domain::business::BusinessRepository;

use crate::auth::owner::AuthenticatedOwner;
use crate::business::error::BusinessError;
use crate::business::views::BusinessView;

pub struct GetBusinessUseCase<B> {
    businesses: B,
}

impl<B: BusinessRepository> GetBusinessUseCase<B> {
    pub const fn new(businesses: B) -> Self {
        Self { businesses }
    }

    pub async fn execute(&self, owner: &AuthenticatedOwner) -> Result<BusinessView, BusinessError> {
        let business = self
            .businesses
            .find_by_owner(owner.user_id)
            .await?
            .ok_or(BusinessError::NotFound)?;
        if business.id() != owner.business_id {
            return Err(BusinessError::Forbidden);
        }
        Ok(BusinessView::new(&business))
    }
}
