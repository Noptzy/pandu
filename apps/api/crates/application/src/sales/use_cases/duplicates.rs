use pandu_domain::sales::SaleRepository;

use crate::auth::owner::AuthenticatedOwner;
use crate::sales::error::SalesError;
use crate::sales::views::DuplicateSales;

pub const MAX_DUPLICATE_ROWS: usize = 500;

pub struct ListDuplicateSalesUseCase<S> {
    sales: S,
}

impl<S: SaleRepository> ListDuplicateSalesUseCase<S> {
    pub const fn new(sales: S) -> Self {
        Self { sales }
    }

    pub async fn execute(&self, owner: &AuthenticatedOwner) -> Result<DuplicateSales, SalesError> {
        let mut rows = self.sales.redundant(owner.business_id).await?;
        let count = u64::try_from(rows.len()).unwrap_or(u64::MAX);
        rows.truncate(MAX_DUPLICATE_ROWS);
        Ok(DuplicateSales { count, rows })
    }
}
