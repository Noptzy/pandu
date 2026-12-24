use chrono::{NaiveDate, Utc};
use pandu_domain::StorageError;
use pandu_domain::production::DailyUnits;
use pandu_domain::sales::{Sale, SaleFacts, SaleRecord};
use sea_orm::prelude::DateTimeWithTimeZone;
use sea_orm::{DerivePartialModel, FromQueryResult};
use uuid::Uuid;

use crate::db::entities::{menu_item, sale};

const UNREADABLE_SALE: &str = "penjualan tersimpan tidak terbaca";

fn corrupt<E>(_: E) -> StorageError {
    StorageError::Corrupt(UNREADABLE_SALE.to_owned())
}

#[derive(Debug, DerivePartialModel)]
#[sea_orm(entity = "sale::Entity", from_query_result)]
pub struct RecordRow {
    pub id: Uuid,
    pub business_id: Uuid,
    pub menu_item_id: Uuid,
    pub sold_on: NaiveDate,
    pub quantity: i32,
    pub revenue: i64,
    pub created_at: DateTimeWithTimeZone,
    #[sea_orm(from_expr = "menu_item::Column::Name")]
    pub product_name: String,
}

#[derive(Debug, DerivePartialModel)]
#[sea_orm(entity = "sale::Entity", from_query_result)]
pub struct FactsRow {
    pub menu_item_id: Uuid,
    pub sold_on: NaiveDate,
    pub quantity: i32,
    pub revenue: i64,
}

#[derive(Debug, FromQueryResult)]
pub struct DailyRow {
    pub menu_item_id: Uuid,
    pub sold_on: NaiveDate,
    pub units: i64,
    pub entries: i64,
}

#[derive(Debug, FromQueryResult)]
pub struct CountRow {
    pub menu_item_id: Uuid,
    pub entries: i64,
}

fn facts(
    menu_item_id: Uuid,
    date: NaiveDate,
    quantity: i32,
    revenue: i64,
) -> Result<SaleFacts, StorageError> {
    Ok(SaleFacts {
        menu_item_id,
        date,
        quantity: u32::try_from(quantity).map_err(corrupt)?,
        revenue,
    })
}

impl TryFrom<RecordRow> for SaleRecord {
    type Error = StorageError;

    fn try_from(row: RecordRow) -> Result<Self, Self::Error> {
        Ok(Self {
            sale: Sale {
                id: row.id,
                business_id: row.business_id,
                facts: facts(row.menu_item_id, row.sold_on, row.quantity, row.revenue)?,
                created_at: row.created_at.with_timezone(&Utc),
            },
            product_name: row.product_name,
        })
    }
}

impl TryFrom<FactsRow> for SaleFacts {
    type Error = StorageError;

    fn try_from(row: FactsRow) -> Result<Self, Self::Error> {
        facts(row.menu_item_id, row.sold_on, row.quantity, row.revenue)
    }
}

impl TryFrom<DailyRow> for DailyUnits {
    type Error = StorageError;

    fn try_from(row: DailyRow) -> Result<Self, Self::Error> {
        Ok(Self {
            menu_item_id: row.menu_item_id,
            date: row.sold_on,
            units: u64::try_from(row.units).map_err(corrupt)?,
            rows: u64::try_from(row.entries).map_err(corrupt)?,
        })
    }
}

impl TryFrom<CountRow> for (Uuid, u64) {
    type Error = StorageError;

    fn try_from(row: CountRow) -> Result<Self, Self::Error> {
        Ok((
            row.menu_item_id,
            u64::try_from(row.entries).map_err(corrupt)?,
        ))
    }
}
