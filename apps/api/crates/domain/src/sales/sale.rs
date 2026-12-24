use chrono::{DateTime, Datelike, NaiveDate, Utc};
use thiserror::Error;
use uuid::Uuid;

pub const MAX_QUANTITY: i64 = 1_000_000;
pub const MAX_REVENUE: i64 = 1_000_000_000_000;
pub const EARLIEST_SALE_YEAR: i32 = 2000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum SaleFieldError {
    #[error("tanggal tidak dikenal")]
    DateInvalid,
    #[error("tanggal di masa depan")]
    DateInFuture,
    #[error("tanggal terlalu lama")]
    DateTooOld,
    #[error("jumlah di luar rentang")]
    QuantityInvalid,
    #[error("pendapatan di luar rentang")]
    RevenueInvalid,
    #[error("menu belum dipilih")]
    MenuItemRequired,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SaleFacts {
    pub menu_item_id: Uuid,
    pub date: NaiveDate,
    pub quantity: u32,
    pub revenue: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sale {
    pub id: Uuid,
    pub business_id: Uuid,
    pub facts: SaleFacts,
    pub created_at: DateTime<Utc>,
}

pub fn check_date(date: NaiveDate, today: NaiveDate) -> Result<NaiveDate, SaleFieldError> {
    if date > today {
        return Err(SaleFieldError::DateInFuture);
    }
    if date.year() < EARLIEST_SALE_YEAR {
        return Err(SaleFieldError::DateTooOld);
    }
    Ok(date)
}

pub fn check_quantity(quantity: i64) -> Result<u32, SaleFieldError> {
    u32::try_from(quantity)
        .ok()
        .filter(|_| (1..=MAX_QUANTITY).contains(&quantity))
        .ok_or(SaleFieldError::QuantityInvalid)
}

pub fn check_revenue(revenue: i64) -> Result<i64, SaleFieldError> {
    Some(revenue)
        .filter(|value| (0..=MAX_REVENUE).contains(value))
        .ok_or(SaleFieldError::RevenueInvalid)
}
