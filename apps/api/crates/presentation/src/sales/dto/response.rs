use chrono::{DateTime, NaiveDate, Utc};
use pandu_application::sales::{DuplicateSales, SalePage};
use pandu_domain::sales::SaleRecord;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::paging::TotalledPageMeta;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SaleResponse {
    pub id: Uuid,
    #[schema(example = "2026-12-16")]
    pub date: NaiveDate,
    pub menu_item_id: Uuid,
    #[schema(example = "Cappuccino")]
    pub product_name: String,
    #[schema(example = 12)]
    pub quantity: u32,
    #[schema(example = 288_000)]
    pub revenue: i64,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct SaleEnvelope {
    pub data: SaleResponse,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct SaleListEnvelope {
    pub data: Vec<SaleResponse>,
    pub meta: TotalledPageMeta,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct DuplicateSalesResponse {
    #[schema(example = 3)]
    pub count: u64,
    pub rows: Vec<SaleResponse>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct DuplicateSalesEnvelope {
    pub data: DuplicateSalesResponse,
}

impl From<&SaleRecord> for SaleResponse {
    fn from(record: &SaleRecord) -> Self {
        let sale = &record.sale;
        Self {
            id: sale.id,
            date: sale.facts.date,
            menu_item_id: sale.facts.menu_item_id,
            product_name: record.product_name.clone(),
            quantity: sale.facts.quantity,
            revenue: sale.facts.revenue,
            created_at: sale.created_at,
        }
    }
}

impl From<&SalePage> for SaleListEnvelope {
    fn from(page: &SalePage) -> Self {
        Self {
            data: page.records.iter().map(SaleResponse::from).collect(),
            meta: page.info.into(),
        }
    }
}

impl From<&DuplicateSales> for DuplicateSalesResponse {
    fn from(found: &DuplicateSales) -> Self {
        Self {
            count: found.count,
            rows: found.rows.iter().map(SaleResponse::from).collect(),
        }
    }
}
