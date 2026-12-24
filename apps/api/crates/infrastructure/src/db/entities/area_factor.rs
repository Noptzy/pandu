use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "area_factor")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub area_id: i16,
    #[sea_orm(primary_key, auto_increment = false)]
    pub profile: String,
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
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::area::Entity",
        from = "Column::AreaId",
        to = "super::area::Column::Id",
        on_delete = "Cascade"
    )]
    Area,
}

impl Related<super::area::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Area.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
