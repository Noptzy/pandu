use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "assistant_turn_approval")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub turn_id: Uuid,
    #[sea_orm(primary_key, auto_increment = false)]
    pub approval_id: Uuid,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::assistant_turn::Entity",
        from = "Column::TurnId",
        to = "super::assistant_turn::Column::Id"
    )]
    Turn,
    #[sea_orm(
        belongs_to = "super::approval::Entity",
        from = "Column::ApprovalId",
        to = "super::approval::Column::Id"
    )]
    Approval,
}

impl ActiveModelBehavior for ActiveModel {}

impl Related<super::approval::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Approval.def()
    }
}
