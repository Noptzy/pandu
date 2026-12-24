use pandu_application::approval::{
    ActionExecutors, DeleteDuplicateSalesExecutor, SaveProductionPlanExecutor,
    SaveWatchlistExecutor,
};

use crate::decision_world::DecisionPorts;
use crate::fake_area_repository::FakeAreaRepository;
use crate::fake_clock::FakeClock;
use crate::fake_kitchen_store::FakeKitchenStore;
use crate::fake_production_store::FakeProductionStore;
use crate::fake_score_cache::FakeScoreCache;
use crate::fake_watchlist_store::FakeWatchlistStore;

pub type FakeSaveWatchlist =
    SaveWatchlistExecutor<FakeWatchlistStore, FakeAreaRepository, FakeScoreCache, FakeClock>;
pub type FakeSavePlan =
    SaveProductionPlanExecutor<FakeKitchenStore, FakeProductionStore, FakeClock>;
pub type FakeDeleteDuplicates = DeleteDuplicateSalesExecutor<FakeKitchenStore>;
pub type FakeExecutors = ActionExecutors<FakeSaveWatchlist, FakeSavePlan, FakeDeleteDuplicates>;

#[must_use]
pub fn executors(ports: &DecisionPorts) -> FakeExecutors {
    ActionExecutors {
        save_watchlist: SaveWatchlistExecutor::new(
            ports.watchlist.clone(),
            ports.areas.clone(),
            ports.cache.clone(),
            ports.clock.clone(),
        ),
        save_production_plan: SaveProductionPlanExecutor::new(
            ports.kitchen.store.clone(),
            ports.kitchen.production.clone(),
            ports.kitchen.clock.clone(),
        ),
        delete_duplicate_sales: DeleteDuplicateSalesExecutor::new(ports.kitchen.store.clone()),
    }
}
