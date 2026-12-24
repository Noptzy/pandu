use chrono::NaiveDate;
use thiserror::Error;
use uuid::Uuid;

use crate::StorageError;
use crate::production::DailyUnits;
use crate::sales::{Sale, SaleFacts};

pub const REDUNDANT_ROW_LIMIT: u64 = 5_000;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SaleWriteError {
    #[error("menu tidak ada di daftar")]
    UnknownMenuItem,
    #[error(transparent)]
    Storage(#[from] StorageError),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SaleRange {
    pub from: NaiveDate,
    pub to: NaiveDate,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaleRecord {
    pub sale: Sale,
    pub product_name: String,
}

pub trait SaleRepository: Send + Sync {
    fn page(
        &self,
        business_id: Uuid,
        range: SaleRange,
        offset: u64,
        limit: u64,
    ) -> impl Future<Output = Result<Vec<SaleRecord>, StorageError>> + Send;

    fn count(
        &self,
        business_id: Uuid,
        range: SaleRange,
        cap: u64,
    ) -> impl Future<Output = Result<u64, StorageError>> + Send;

    fn insert(&self, sales: &[Sale]) -> impl Future<Output = Result<(), SaleWriteError>> + Send;

    fn delete(
        &self,
        business_id: Uuid,
        ids: &[Uuid],
    ) -> impl Future<Output = Result<u64, StorageError>> + Send;

    fn redundant(
        &self,
        business_id: Uuid,
    ) -> impl Future<Output = Result<Vec<SaleRecord>, StorageError>> + Send;

    fn facts_between(
        &self,
        business_id: Uuid,
        range: SaleRange,
    ) -> impl Future<Output = Result<Vec<SaleFacts>, StorageError>> + Send;

    fn daily_units(
        &self,
        business_id: Uuid,
        from: NaiveDate,
        to: NaiveDate,
    ) -> impl Future<Output = Result<Vec<DailyUnits>, StorageError>> + Send;

    fn counts_by_menu_item(
        &self,
        business_id: Uuid,
    ) -> impl Future<Output = Result<Vec<(Uuid, u64)>, StorageError>> + Send;
}

pub trait SaleRemover<U>: Send + Sync {
    fn delete_extra_copies_within(
        &self,
        unit: &mut U,
        business_id: Uuid,
        ids: &[Uuid],
    ) -> impl Future<Output = Result<(), StorageError>> + Send;
}
