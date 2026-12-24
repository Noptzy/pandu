use thiserror::Error;

use super::note::ProductionNote;

pub const SAFETY_BUFFER_PERCENT: u128 = 15;
pub const MAX_INPUT: i64 = 1_000_000_000;

const PERCENT: u128 = 100;
const BUFFERED_PERCENT: u128 = PERCENT + SAFETY_BUFFER_PERCENT;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuantityField {
    UnitsSold,
    WindowDays,
    Stock,
    ShelfLifeDays,
}

impl QuantityField {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::UnitsSold => "jumlah terjual",
            Self::WindowDays => "lama pengamatan penjualan",
            Self::Stock => "stok",
            Self::ShelfLifeDays => "masa simpan",
        }
    }

    #[must_use]
    pub const fn minimum(self) -> i64 {
        match self {
            Self::UnitsSold | Self::Stock => 0,
            Self::WindowDays | Self::ShelfLifeDays => 1,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum QuantityError {
    #[error(
        "{} bernilai {}, harus bilangan bulat dari {} sampai {}",
        .field.label(), .value, .field.minimum(), MAX_INPUT
    )]
    OutOfRange { field: QuantityField, value: i64 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProductionInput {
    units_sold: u32,
    window_days: u32,
    stock: u32,
    shelf_life_days: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProductionDecision {
    pub quantity: u32,
    pub note: Option<ProductionNote>,
}

fn checked(field: QuantityField, value: i64) -> Result<u32, QuantityError> {
    Some(value)
        .filter(|candidate| (field.minimum()..=MAX_INPUT).contains(candidate))
        .and_then(|candidate| u32::try_from(candidate).ok())
        .ok_or(QuantityError::OutOfRange { field, value })
}

fn skip(note: ProductionNote) -> ProductionDecision {
    ProductionDecision {
        quantity: 0,
        note: Some(note),
    }
}

impl ProductionInput {
    pub fn new(
        units_sold: i64,
        window_days: i64,
        stock: i64,
        shelf_life_days: i64,
    ) -> Result<Self, QuantityError> {
        Ok(Self {
            units_sold: checked(QuantityField::UnitsSold, units_sold)?,
            window_days: checked(QuantityField::WindowDays, window_days)?,
            stock: checked(QuantityField::Stock, stock)?,
            shelf_life_days: checked(QuantityField::ShelfLifeDays, shelf_life_days)?,
        })
    }

    #[must_use]
    pub fn decide(&self) -> ProductionDecision {
        let sold = u128::from(self.units_sold);
        let days = u128::from(self.window_days);
        let stock = u128::from(self.stock);
        let shelf_life = u128::from(self.shelf_life_days);
        if sold == 0 {
            return skip(ProductionNote::NoSalesYet);
        }
        if stock * days * PERCENT > shelf_life * sold * BUFFERED_PERCENT {
            return skip(ProductionNote::StockOutlastsShelfLife {
                stock: self.stock,
                cover_tenths: (stock * days * 20 + sold) / (sold * 2),
                shelf_life_days: self.shelf_life_days,
            });
        }
        let need = (sold * BUFFERED_PERCENT).div_ceil(days * PERCENT);
        match need.checked_sub(stock).filter(|missing| *missing > 0) {
            Some(missing) => ProductionDecision {
                quantity: u32::try_from(missing).unwrap_or(u32::MAX),
                note: None,
            },
            None => skip(ProductionNote::StockStillEnough),
        }
    }
}
