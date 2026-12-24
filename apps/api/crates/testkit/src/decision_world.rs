use pandu_application::approval::{
    ApproveApprovalUseCase, ListApprovalsUseCase, RejectApprovalUseCase, RequestApprovalUseCase,
};
use pandu_application::auth::AuthenticatedOwner;
use pandu_application::watchlist::{
    AddWatchlistCommand, AddWatchlistUseCase, ListWatchlistUseCase, RemoveWatchlistUseCase,
};
use pandu_domain::approval::{ActionSummary, Approval, ApprovalAction, ApprovalRecord};
use pandu_domain::area::Profile;
use pandu_domain::ports::Clock;
use uuid::Uuid;

use crate::area_records::thirty_area_records;
use crate::fake_action_executor::FakeActionExecutor;
use crate::fake_approval_store::FakeApprovalStore;
use crate::fake_area_repository::FakeAreaRepository;
use crate::fake_clock::FakeClock;
use crate::fake_score_cache::FakeScoreCache;
use crate::fake_watchlist_store::FakeWatchlistStore;
use crate::kitchen_world::KitchenPorts;

pub use crate::decision_executors::{FakeExecutors, FakeSaveWatchlist, executors};

#[derive(Clone)]
pub struct DecisionPorts {
    pub approvals: FakeApprovalStore,
    pub watchlist: FakeWatchlistStore,
    pub areas: FakeAreaRepository,
    pub cache: FakeScoreCache,
    pub clock: FakeClock,
    pub kitchen: KitchenPorts,
}

#[must_use]
pub fn decision_ports() -> DecisionPorts {
    let clock = FakeClock::default();
    DecisionPorts {
        approvals: FakeApprovalStore::default(),
        watchlist: FakeWatchlistStore::default(),
        areas: FakeAreaRepository::default()
            .with_records(Profile::Coffee, thirty_area_records())
            .with_records(Profile::Eatery, thirty_area_records()),
        cache: FakeScoreCache::default(),
        kitchen: KitchenPorts {
            clock: clock.clone(),
            ..KitchenPorts::default()
        },
        clock,
    }
}

#[must_use]
pub fn owner(number: u128) -> AuthenticatedOwner {
    AuthenticatedOwner {
        user_id: Uuid::from_u128(number),
        business_id: Uuid::from_u128(number + 1000),
    }
}

#[must_use]
pub fn seed_pending(ports: &DecisionPorts, owner: &AuthenticatedOwner, area_id: u32) -> Uuid {
    let id = Uuid::new_v4();
    let record = pending_record(ports, id, owner.business_id, save_watchlist(area_id));
    ports.approvals.seed(record);
    id
}

#[must_use]
pub fn request_approval(
    ports: &DecisionPorts,
) -> RequestApprovalUseCase<FakeApprovalStore, FakeExecutors, FakeClock> {
    RequestApprovalUseCase::new(
        ports.approvals.clone(),
        executors(ports),
        ports.clock.clone(),
    )
}

#[must_use]
pub fn list_approvals(ports: &DecisionPorts) -> ListApprovalsUseCase<FakeApprovalStore> {
    ListApprovalsUseCase::new(ports.approvals.clone())
}

#[must_use]
pub fn approve_approval(
    ports: &DecisionPorts,
) -> ApproveApprovalUseCase<FakeApprovalStore, FakeExecutors, FakeClock> {
    ApproveApprovalUseCase::new(
        ports.approvals.clone(),
        executors(ports),
        ports.clock.clone(),
    )
}

#[must_use]
pub fn approve_with(
    ports: &DecisionPorts,
    executor: &FakeActionExecutor,
) -> ApproveApprovalUseCase<FakeApprovalStore, FakeActionExecutor, FakeClock> {
    ApproveApprovalUseCase::new(
        ports.approvals.clone(),
        executor.clone(),
        ports.clock.clone(),
    )
}

#[must_use]
pub fn reject_approval(
    ports: &DecisionPorts,
) -> RejectApprovalUseCase<FakeApprovalStore, FakeClock> {
    RejectApprovalUseCase::new(ports.approvals.clone(), ports.clock.clone())
}

#[must_use]
pub fn add_watchlist(
    ports: &DecisionPorts,
) -> AddWatchlistUseCase<FakeWatchlistStore, FakeAreaRepository, FakeScoreCache, FakeClock> {
    AddWatchlistUseCase::new(
        ports.watchlist.clone(),
        ports.areas.clone(),
        ports.cache.clone(),
        ports.clock.clone(),
    )
}

#[must_use]
pub fn list_watchlist(
    ports: &DecisionPorts,
) -> ListWatchlistUseCase<FakeWatchlistStore, FakeAreaRepository, FakeScoreCache> {
    ListWatchlistUseCase::new(
        ports.watchlist.clone(),
        ports.areas.clone(),
        ports.cache.clone(),
    )
}

#[must_use]
pub fn remove_watchlist(ports: &DecisionPorts) -> RemoveWatchlistUseCase<FakeWatchlistStore> {
    RemoveWatchlistUseCase::new(ports.watchlist.clone())
}

#[must_use]
pub fn add_command(area_id: i32, profile: &str) -> AddWatchlistCommand {
    AddWatchlistCommand {
        area_id: Some(area_id),
        profile: profile.to_owned(),
        note: None,
    }
}

#[must_use]
pub fn save_watchlist(area_id: u32) -> ApprovalAction {
    ApprovalAction::SaveWatchlist {
        area_id,
        profile: Profile::Coffee,
    }
}

#[must_use]
pub fn pending_record(
    ports: &DecisionPorts,
    id: Uuid,
    business_id: Uuid,
    action: ApprovalAction,
) -> ApprovalRecord {
    let approval =
        Approval::request(id, business_id, action, ports.clock.now()).expect("a valid action");
    ApprovalRecord {
        approval,
        summary: ActionSummary {
            title: "Simpan ke daftar incaran".to_owned(),
            description: "Menunggu persetujuan".to_owned(),
            details: Vec::new(),
        },
        decided_by_name: None,
    }
}
