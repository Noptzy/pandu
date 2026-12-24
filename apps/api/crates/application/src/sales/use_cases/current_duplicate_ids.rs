use pandu_domain::sales::SaleRepository;
use uuid::Uuid;

use crate::sales::error::SalesError;

pub struct CurrentDuplicateSaleIdsUseCase<S> {
    sales: S,
}

impl<S: SaleRepository> CurrentDuplicateSaleIdsUseCase<S> {
    pub const fn new(sales: S) -> Self {
        Self { sales }
    }

    pub async fn execute(&self, business_id: Uuid) -> Result<Vec<Uuid>, SalesError> {
        let rows = self.sales.redundant(business_id).await?;
        Ok(rows.into_iter().map(|row| row.sale.id).collect())
    }
}
