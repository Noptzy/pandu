use chrono::{DateTime, Utc};
use pandu_application::menu::{MenuItemView, MenuPage};
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::paging::TotalledPageMeta;

#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct MenuItemResponse {
    pub id: Uuid,
    #[schema(example = "Cappuccino")]
    pub name: String,
    #[schema(example = "minuman")]
    pub category: String,
    #[schema(example = 24000)]
    pub price: i64,
    #[schema(example = 8500)]
    pub cost: i64,
    #[schema(example = 6)]
    pub stock: u32,
    #[schema(example = 1)]
    pub shelf_life_days: u32,
    #[schema(example = "porsi")]
    pub unit: String,
    #[schema(example = 30)]
    pub sales_count: u64,
    #[schema(example = 34.0)]
    pub daily_sales: f64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct MenuItemEnvelope {
    pub data: MenuItemResponse,
}

#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct MenuListEnvelope {
    pub data: Vec<MenuItemResponse>,
    pub meta: TotalledPageMeta,
}

impl From<&MenuItemView> for MenuItemResponse {
    fn from(view: &MenuItemView) -> Self {
        let item = &view.item;
        Self {
            id: item.id,
            name: item.fields.name.clone(),
            category: item.fields.category.as_str().to_owned(),
            price: item.fields.price,
            cost: item.fields.cost,
            stock: item.fields.stock,
            shelf_life_days: item.fields.shelf_life_days,
            unit: item.fields.unit.as_str().to_owned(),
            sales_count: view.sales_count,
            daily_sales: view.daily_sales,
            created_at: item.created_at,
            updated_at: item.updated_at,
        }
    }
}

impl From<&MenuPage> for MenuListEnvelope {
    fn from(page: &MenuPage) -> Self {
        Self {
            data: page.items.iter().map(MenuItemResponse::from).collect(),
            meta: page.info.into(),
        }
    }
}
