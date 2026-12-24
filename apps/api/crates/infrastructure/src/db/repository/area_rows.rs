use sea_orm::DerivePartialModel;

use crate::db::entities::{area, area_factor};

#[derive(Debug, Clone, PartialEq, DerivePartialModel)]
#[sea_orm(entity = "area::Entity", from_query_result)]
pub struct AreaRow {
    pub id: i16,
    pub name: String,
    pub population: i32,
    pub area_m2: i64,
    pub count_cafe: i32,
    pub count_restaurant: i32,
    pub count_snack: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, DerivePartialModel)]
#[sea_orm(entity = "area_factor::Entity", from_query_result)]
pub struct FactorRow {
    pub area_id: i16,
    pub factor_d: i32,
    pub factor_f: i32,
    pub factor_p: i32,
    pub factor_k: i32,
    pub factor_a: i32,
    pub factor_g: i32,
    pub confidence: String,
    pub competitors: i32,
    pub competitors_certain: i32,
    pub potential_customers: i32,
    pub reasons: Vec<String>,
    pub risks: Vec<String>,
}
