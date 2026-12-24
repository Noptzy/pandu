use pandu_application::menu::MenuListInput;
use pandu_domain::menu::MenuInput;
use serde::Deserialize;
use utoipa::ToSchema;

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MenuListQuery {
    pub search: Option<String>,
    pub category: Option<String>,
    pub sort: Option<String>,
    pub order: Option<String>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

impl From<MenuListQuery> for MenuListInput {
    fn from(query: MenuListQuery) -> Self {
        Self {
            search: query.search,
            category: query.category,
            sort: query.sort,
            order: query.order,
            page: query.page,
            page_size: query.page_size,
        }
    }
}

#[derive(Debug, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateMenuItemRequest {
    #[schema(
        required = true,
        example = "Cappuccino",
        min_length = 2,
        max_length = 80
    )]
    pub name: Option<String>,
    #[schema(example = "minuman", pattern = "^(minuman|makanan|camilan|lainnya)$")]
    pub category: Option<String>,
    #[schema(required = true, example = 24000, minimum = 1)]
    pub price: Option<i64>,
    #[schema(required = true, example = 8500, minimum = 1)]
    pub cost: Option<i64>,
    #[schema(required = true, example = 6, minimum = 0)]
    pub stock: Option<i64>,
    #[schema(required = true, example = 1, minimum = 1)]
    pub shelf_life_days: Option<i64>,
    #[schema(example = "porsi", pattern = "^(porsi|gelas|pcs)$")]
    pub unit: Option<String>,
}

#[derive(Debug, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateMenuItemRequest {
    #[schema(example = "Cappuccino", min_length = 2, max_length = 80)]
    pub name: Option<String>,
    #[schema(example = "minuman", pattern = "^(minuman|makanan|camilan|lainnya)$")]
    pub category: Option<String>,
    #[schema(example = 25000, minimum = 1)]
    pub price: Option<i64>,
    #[schema(example = 9000, minimum = 1)]
    pub cost: Option<i64>,
    #[schema(example = 4, minimum = 0)]
    pub stock: Option<i64>,
    #[schema(example = 2, minimum = 1)]
    pub shelf_life_days: Option<i64>,
    #[schema(example = "gelas", pattern = "^(porsi|gelas|pcs)$")]
    pub unit: Option<String>,
}

impl From<CreateMenuItemRequest> for MenuInput {
    fn from(request: CreateMenuItemRequest) -> Self {
        Self {
            name: request.name,
            category: request.category,
            price: request.price,
            cost: request.cost,
            stock: request.stock,
            shelf_life_days: request.shelf_life_days,
            unit: request.unit,
        }
    }
}

impl From<UpdateMenuItemRequest> for MenuInput {
    fn from(request: UpdateMenuItemRequest) -> Self {
        Self {
            name: request.name,
            category: request.category,
            price: request.price,
            cost: request.cost,
            stock: request.stock,
            shelf_life_days: request.shelf_life_days,
            unit: request.unit,
        }
    }
}
