use std::str::FromStr;

use thiserror::Error;

use super::kind::{Category, Unit};

pub const MENU_NAME_MIN_CHARS: usize = 2;
pub const MENU_NAME_MAX_CHARS: usize = 80;
pub const MAX_RUPIAH: i64 = 1_000_000_000;
pub const MAX_STOCK: i64 = 1_000_000;
pub const MAX_SHELF_LIFE_DAYS: i64 = 3_650;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MenuInput {
    pub name: Option<String>,
    pub category: Option<String>,
    pub price: Option<i64>,
    pub cost: Option<i64>,
    pub stock: Option<i64>,
    pub shelf_life_days: Option<i64>,
    pub unit: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum MenuFieldError {
    #[error("nama menu wajib diisi")]
    NameRequired,
    #[error("nama menu terlalu pendek")]
    NameTooShort,
    #[error("nama menu terlalu panjang")]
    NameTooLong,
    #[error("nama menu berisi karakter kontrol")]
    NameInvalid,
    #[error("kategori tidak dikenal")]
    CategoryUnknown,
    #[error("harga jual di luar rentang")]
    PriceInvalid,
    #[error("modal di luar rentang")]
    CostInvalid,
    #[error("modal melebihi harga jual")]
    CostAbovePrice,
    #[error("stok di luar rentang")]
    StockInvalid,
    #[error("masa simpan di luar rentang")]
    ShelfLifeInvalid,
    #[error("satuan tidak dikenal")]
    UnitUnknown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuFields {
    pub name: String,
    pub category: Category,
    pub price: i64,
    pub cost: i64,
    pub stock: u32,
    pub shelf_life_days: u32,
    pub unit: Unit,
}

fn name_of(raw: Option<&str>) -> Result<String, MenuFieldError> {
    let name = raw.map_or_default(str::trim);
    if name.is_empty() {
        return Err(MenuFieldError::NameRequired);
    }
    if name.chars().any(char::is_control) {
        return Err(MenuFieldError::NameInvalid);
    }
    match name.chars().count() {
        count if count < MENU_NAME_MIN_CHARS => Err(MenuFieldError::NameTooShort),
        count if count > MENU_NAME_MAX_CHARS => Err(MenuFieldError::NameTooLong),
        _ => Ok(name.to_owned()),
    }
}

fn whole(
    raw: Option<i64>,
    minimum: i64,
    maximum: i64,
    error: MenuFieldError,
) -> Result<i64, MenuFieldError> {
    raw.filter(|value| (minimum..=maximum).contains(value))
        .ok_or(error)
}

fn keyword<T: FromStr>(
    raw: Option<&str>,
    fallback: T,
    error: MenuFieldError,
) -> Result<T, MenuFieldError> {
    raw.map_or(Ok(fallback), |value| value.parse().map_err(|_| error))
}

fn keep<T>(result: Result<T, MenuFieldError>, errors: &mut Vec<MenuFieldError>) -> Option<T> {
    result.map_err(|error| errors.push(error)).ok()
}

impl MenuFields {
    pub fn check(input: &MenuInput) -> Result<Self, Vec<MenuFieldError>> {
        let mut errors = Vec::new();
        let name = keep(name_of(input.name.as_deref()), &mut errors);
        let category = keep(
            keyword(
                input.category.as_deref(),
                Category::Other,
                MenuFieldError::CategoryUnknown,
            ),
            &mut errors,
        );
        let price = keep(
            whole(input.price, 1, MAX_RUPIAH, MenuFieldError::PriceInvalid),
            &mut errors,
        );
        let cost = keep(
            whole(input.cost, 1, MAX_RUPIAH, MenuFieldError::CostInvalid),
            &mut errors,
        );
        if price.zip(cost).is_some_and(|(price, cost)| cost > price) {
            errors.push(MenuFieldError::CostAbovePrice);
        }
        let stock = keep(
            whole(input.stock, 0, MAX_STOCK, MenuFieldError::StockInvalid),
            &mut errors,
        );
        let shelf_life = keep(
            whole(
                input.shelf_life_days,
                1,
                MAX_SHELF_LIFE_DAYS,
                MenuFieldError::ShelfLifeInvalid,
            ),
            &mut errors,
        );
        let unit = keep(
            keyword(
                input.unit.as_deref(),
                Unit::Portion,
                MenuFieldError::UnitUnknown,
            ),
            &mut errors,
        );
        match (name, category, price, cost, stock, shelf_life, unit) {
            (
                Some(name),
                Some(category),
                Some(price),
                Some(cost),
                Some(stock),
                Some(shelf),
                Some(unit),
            ) if errors.is_empty() => Ok(Self {
                name,
                category,
                price,
                cost,
                stock: u32::try_from(stock).unwrap_or_default(),
                shelf_life_days: u32::try_from(shelf).unwrap_or(1),
                unit,
            }),
            _ => Err(errors),
        }
    }

    #[must_use]
    pub const fn margin(&self) -> i64 {
        self.price - self.cost
    }
}

impl MenuInput {
    #[must_use]
    pub fn over(self, current: &MenuFields) -> Self {
        Self {
            name: self.name.or_else(|| Some(current.name.clone())),
            category: self
                .category
                .or_else(|| Some(current.category.as_str().to_owned())),
            price: self.price.or(Some(current.price)),
            cost: self.cost.or(Some(current.cost)),
            stock: self.stock.or(Some(i64::from(current.stock))),
            shelf_life_days: self
                .shelf_life_days
                .or(Some(i64::from(current.shelf_life_days))),
            unit: self.unit.or_else(|| Some(current.unit.as_str().to_owned())),
        }
    }
}
