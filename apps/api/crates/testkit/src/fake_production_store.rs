use std::collections::HashMap;
use std::future::ready;
use std::sync::{Arc, Mutex};

use chrono::{DateTime, Utc};
use pandu_domain::StorageError;
use pandu_domain::production::{PlanWriter, ProductionRepository};
use pandu_domain::production::{ProductionPlan, WeightSetting};
use uuid::Uuid;

use crate::fake_unit::FakeUnit;

#[derive(Default)]
struct State {
    weights: Mutex<HashMap<Uuid, WeightSetting>>,
    plans: Mutex<Vec<ProductionPlan>>,
    failure: Mutex<Option<StorageError>>,
}

#[derive(Clone, Default)]
pub struct FakeProductionStore {
    state: Arc<State>,
}

impl FakeProductionStore {
    pub fn fail_with(&self, error: StorageError) {
        *self.state.failure.lock().expect("failure lock") = Some(error);
    }

    #[must_use]
    pub fn saved_weights(&self, business_id: Uuid) -> Option<WeightSetting> {
        let weights = self.state.weights.lock().expect("weights lock");
        weights.get(&business_id).copied()
    }

    pub fn seed_plan(&self, plan: ProductionPlan) {
        self.state.plans.lock().expect("plans lock").push(plan);
    }

    #[must_use]
    pub fn plans(&self) -> Vec<ProductionPlan> {
        self.state.plans.lock().expect("plans lock").clone()
    }

    fn reach(&self) -> Result<(), StorageError> {
        let failure = self.state.failure.lock().expect("failure lock");
        failure.clone().map_or(Ok(()), Err)
    }
}

impl ProductionRepository for FakeProductionStore {
    fn find_weights(
        &self,
        business_id: Uuid,
    ) -> impl Future<Output = Result<Option<WeightSetting>, StorageError>> + Send {
        ready(self.reach().map(|()| self.saved_weights(business_id)))
    }

    fn save_weights(
        &self,
        business_id: Uuid,
        setting: &WeightSetting,
        _at: DateTime<Utc>,
    ) -> impl Future<Output = Result<(), StorageError>> + Send {
        ready(self.reach().map(|()| {
            let mut weights = self.state.weights.lock().expect("weights lock");
            weights.insert(business_id, *setting);
        }))
    }

    fn latest_plan(
        &self,
        business_id: Uuid,
    ) -> impl Future<Output = Result<Option<ProductionPlan>, StorageError>> + Send {
        ready(self.reach().map(|()| {
            self.plans()
                .into_iter()
                .filter(|plan| plan.business_id == business_id)
                .max_by_key(|plan| (plan.approved_at, plan.id))
        }))
    }
}

impl PlanWriter<FakeUnit> for FakeProductionStore {
    fn insert_within(
        &self,
        unit: &mut FakeUnit,
        plan: &ProductionPlan,
    ) -> impl Future<Output = Result<(), StorageError>> + Send {
        ready(self.reach().map(|()| {
            let (store, plan) = (self.clone(), plan.clone());
            unit.on_commit(move || store.seed_plan(plan));
        }))
    }
}
