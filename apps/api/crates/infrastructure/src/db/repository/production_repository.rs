use chrono::{DateTime, Utc};
use pandu_domain::StorageError;
use pandu_domain::production::{PlanWriter, ProductionRepository};
use pandu_domain::production::{ProductionPlan, WeightSetting};
use sea_orm::sea_query::OnConflict;
use sea_orm::{
    ColumnTrait, DatabaseConnection, DatabaseTransaction, EntityTrait, QueryFilter, QueryOrder,
};
use uuid::Uuid;

use super::production_mapper::{plan_active_model, to_plan, to_setting, weight_active_model};
use crate::db::business_scope::in_business_tx;
use crate::db::entities::{production_plan, production_weight};
use crate::db::map_db_err::map_db_err;

#[derive(Clone)]
pub struct SeaOrmProductionRepository {
    db: DatabaseConnection,
}

impl SeaOrmProductionRepository {
    #[must_use]
    pub const fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

fn weight_upsert() -> OnConflict {
    use production_weight::Column;
    OnConflict::column(Column::BusinessId)
        .update_columns([
            Column::Preset,
            Column::Jual,
            Column::Margin,
            Column::Tumbuh,
            Column::Putar,
            Column::Biaya,
            Column::Basi,
            Column::UpdatedAt,
        ])
        .to_owned()
}

impl ProductionRepository for SeaOrmProductionRepository {
    async fn find_weights(&self, business_id: Uuid) -> Result<Option<WeightSetting>, StorageError> {
        in_business_tx(&self.db, business_id, |tx| async move {
            production_weight::Entity::find_by_id(business_id)
                .one(tx.as_ref())
                .await
        })
        .await
        .map_err(|error| map_db_err(&error))?
        .as_ref()
        .map(to_setting)
        .transpose()
    }

    async fn save_weights(
        &self,
        business_id: Uuid,
        setting: &WeightSetting,
        at: DateTime<Utc>,
    ) -> Result<(), StorageError> {
        let row = &weight_active_model(business_id, setting, at)?;
        in_business_tx(&self.db, business_id, |tx| async move {
            production_weight::Entity::insert(row.clone())
                .on_conflict(weight_upsert())
                .exec_without_returning(tx.as_ref())
                .await
        })
        .await
        .map(|_| ())
        .map_err(|error| map_db_err(&error))
    }

    async fn latest_plan(&self, business_id: Uuid) -> Result<Option<ProductionPlan>, StorageError> {
        in_business_tx(&self.db, business_id, |tx| async move {
            production_plan::Entity::find()
                .filter(production_plan::Column::BusinessId.eq(business_id))
                .order_by_desc(production_plan::Column::ApprovedAt)
                .order_by_desc(production_plan::Column::Id)
                .one(tx.as_ref())
                .await
        })
        .await
        .map_err(|error| map_db_err(&error))?
        .map(to_plan)
        .transpose()
    }
}

impl PlanWriter<DatabaseTransaction> for SeaOrmProductionRepository {
    async fn insert_within(
        &self,
        unit: &mut DatabaseTransaction,
        plan: &ProductionPlan,
    ) -> Result<(), StorageError> {
        production_plan::Entity::insert(plan_active_model(plan)?)
            .exec_without_returning(unit)
            .await
            .map(|_| ())
            .map_err(|error| map_db_err(&error))
    }
}
