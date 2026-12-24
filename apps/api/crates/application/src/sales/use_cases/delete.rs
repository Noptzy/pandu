use pandu_domain::sales::SaleRepository;
use uuid::Uuid;

use crate::auth::owner::AuthenticatedOwner;
use crate::sales::error::SalesError;

pub struct DeleteSaleUseCase<S> {
    sales: S,
}

impl<S: SaleRepository> DeleteSaleUseCase<S> {
    pub const fn new(sales: S) -> Self {
        Self { sales }
    }

    pub async fn execute(&self, owner: &AuthenticatedOwner, id: Uuid) -> Result<(), SalesError> {
        match self.sales.delete(owner.business_id, &[id]).await? {
            0 => Err(SalesError::NotFound),
            _ => Ok(()),
        }
    }
}
