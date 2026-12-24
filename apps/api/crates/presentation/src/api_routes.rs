use axum::Router;
use utoipa::{OpenApi, openapi::OpenApi as OpenApiDocument};
use utoipa_axum::router::OpenApiRouter;

use crate::{
    approval, area, assistant, auth, business, health, map, menu, openapi::ApiDoc, production,
    sales, state::AppState, watchlist,
};

pub fn api_routes() -> (Router<AppState>, OpenApiDocument) {
    OpenApiRouter::<AppState>::with_openapi(ApiDoc::openapi())
        .merge(health::routes())
        .merge(area::routes())
        .merge(auth::routes())
        .merge(business::routes())
        .merge(map::routes())
        .merge(approval::routes())
        .merge(watchlist::routes())
        .merge(menu::routes())
        .merge(sales::routes())
        .merge(production::routes())
        .merge(assistant::routes())
        .split_for_parts()
}
