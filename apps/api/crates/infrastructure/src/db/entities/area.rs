use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
#[sea_orm(table_name = "area")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: i16,
    #[sea_orm(unique)]
    pub name: String,
    pub population: i32,
    pub area_m2: i64,
    pub count_cafe: i32,
    pub count_restaurant: i32,
    pub count_snack: i32,
    #[sea_orm(column_type = "JsonBinary")]
    pub geometry: Json,
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(has_many = "super::area_factor::Entity")]
    AreaFactor,
}

impl Related<super::area_factor::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::AreaFactor.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
