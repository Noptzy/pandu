use pandu_application::sales::{SaleInput, SaleListInput};
use serde::Deserialize;
use utoipa::ToSchema;

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaleListQuery {
    pub from: Option<String>,
    pub to: Option<String>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

impl From<SaleListQuery> for SaleListInput {
    fn from(query: SaleListQuery) -> Self {
        Self {
            from: query.from,
            to: query.to,
            page: query.page,
            page_size: query.page_size,
        }
    }
}

#[derive(Debug, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateSaleRequest {
    #[schema(required = true, example = "2026-12-16")]
    pub date: Option<String>,
    #[schema(required = true, example = "0192f0c4-7b1e-7c3a-9d2f-4b6a1e8c5d10")]
    pub menu_item_id: Option<String>,
    #[schema(required = true, example = 12, minimum = 1)]
    pub quantity: Option<i64>,
    #[schema(required = true, example = 288_000, minimum = 0)]
    pub revenue: Option<i64>,
}

impl From<CreateSaleRequest> for SaleInput {
    fn from(request: CreateSaleRequest) -> Self {
        Self {
            date: request.date,
            menu_item_id: request.menu_item_id,
            quantity: request.quantity,
            revenue: request.revenue,
        }
    }
}
