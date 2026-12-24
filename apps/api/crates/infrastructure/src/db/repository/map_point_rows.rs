use sea_orm::DerivePartialModel;

use crate::db::entities::{crowd_puller, fnb_point};

#[derive(Debug, Clone, PartialEq, DerivePartialModel)]
#[sea_orm(entity = "fnb_point::Entity", from_query_result)]
pub struct FnbPointRow {
    pub category: String,
    pub name: String,
    pub lon: f64,
    pub lat: f64,
}

#[derive(Debug, Clone, PartialEq, DerivePartialModel)]
#[sea_orm(entity = "crowd_puller::Entity", from_query_result)]
pub struct CrowdPullerRow {
    pub kind: String,
    pub name: String,
    pub lon: f64,
    pub lat: f64,
}
