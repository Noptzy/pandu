use sea_orm::DerivePartialModel;
use sea_orm::prelude::Json;

use crate::db::entities::area;

#[derive(Debug, Clone, PartialEq, DerivePartialModel)]
#[sea_orm(entity = "area::Entity", from_query_result)]
pub struct AreaShapeRow {
    pub id: i16,
    pub name: String,
    pub geometry: Json,
}
