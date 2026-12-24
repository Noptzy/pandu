use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::StorageError;
use crate::production::{ProductionPlan, WeightSetting};

pub trait ProductionRepository: Send + Sync {
    fn find_weights(
        &self,
        business_id: Uuid,
    ) -> impl Future<Output = Result<Option<WeightSetting>, StorageError>> + Send;

    fn save_weights(
        &self,
        business_id: Uuid,
        setting: &WeightSetting,
        at: DateTime<Utc>,
    ) -> impl Future<Output = Result<(), StorageError>> + Send;

    fn latest_plan(
        &self,
        business_id: Uuid,
    ) -> impl Future<Output = Result<Option<ProductionPlan>, StorageError>> + Send;
}

pub trait PlanWriter<U>: Send + Sync {
    fn insert_within(
        &self,
        unit: &mut U,
        plan: &ProductionPlan,
    ) -> impl Future<Output = Result<(), StorageError>> + Send;
}
