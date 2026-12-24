use std::sync::Arc;

use pandu_application::UseCases;
use pandu_application::approval::ApprovalUseCases;
use pandu_application::area::{AreaUseCases, MapUseCases};
use pandu_application::auth::{AuthUseCases, RecoveryUseCases};
use pandu_application::business::BusinessUseCases;
use pandu_application::idempotency::IdempotencyUseCases;
use pandu_application::menu::MenuUseCases;
use pandu_application::production::ProductionUseCases;
use pandu_application::sales::SalesUseCases;
use pandu_application::watchlist::WatchlistUseCases;
use pandu_presentation::{AppState, WebSettings};

use crate::decision_world::{DecisionPorts, decision_ports, executors};
use crate::fake_area_repository::FakeAreaRepository;
use crate::fake_area_shape_repository::FakeAreaShapeRepository;
use crate::fake_auth_ports::{FakeAuthPorts, fake_auth_ports};
use crate::fake_idempotency_store::FakeIdempotencyStore;
use crate::fake_map_point_repository::FakeMapPointRepository;
use crate::fake_readiness::FakeReadiness;
use crate::fake_recovery_ports::{FakeRecoveryPorts, fake_recovery_ports};
use crate::fake_score_cache::FakeScoreCache;
use crate::offline_assistant::OfflineAssistant;

pub const ORIGIN: &str = "http://localhost:5180";

#[derive(Clone)]
pub struct FakeServices {
    pub expose_docs: bool,
    pub cookie_secure: bool,
    pub areas: FakeAreaRepository,
    pub cache: FakeScoreCache,
    pub points: FakeMapPointRepository,
    pub shapes: FakeAreaShapeRepository,
    pub auth: FakeAuthPorts,
    pub recovery: FakeRecoveryPorts,
    pub decisions: DecisionPorts,
    pub idempotency: FakeIdempotencyStore,
    pub readiness: FakeReadiness,
}

impl Default for FakeServices {
    fn default() -> Self {
        Self::signed_in_with(fake_auth_ports())
    }
}

impl FakeServices {
    #[must_use]
    pub fn signed_in_with(auth: FakeAuthPorts) -> Self {
        Self {
            expose_docs: false,
            cookie_secure: false,
            areas: FakeAreaRepository::default(),
            cache: FakeScoreCache::default(),
            points: FakeMapPointRepository::default(),
            shapes: FakeAreaShapeRepository::default(),
            recovery: fake_recovery_ports(&auth),
            auth,
            decisions: decision_ports(),
            idempotency: FakeIdempotencyStore::default(),
            readiness: FakeReadiness::default(),
        }
    }

    #[must_use]
    pub fn settings(&self) -> WebSettings {
        WebSettings {
            expose_docs: self.expose_docs,
            public_origin: ORIGIN.to_owned(),
            cookie_secure: self.cookie_secure,
        }
    }

    #[must_use]
    pub fn use_cases(&self) -> UseCases {
        let auth = self.auth.clone();
        let decisions = &self.decisions;
        let kitchen = &decisions.kitchen;
        UseCases {
            areas: Arc::new(AreaUseCases::new(self.areas.clone(), self.cache.clone())),
            map: Arc::new(MapUseCases::new(self.points.clone(), self.shapes.clone())),
            auth: Arc::new(AuthUseCases::new(auth.clone())),
            recovery: Arc::new(RecoveryUseCases::new(self.recovery.use_case_ports())),
            business: Arc::new(BusinessUseCases::new(auth.users, auth.clock, auth.sessions)),
            approvals: Arc::new(ApprovalUseCases::new(
                decisions.approvals.clone(),
                executors(decisions),
                decisions.clock.clone(),
            )),
            watchlist: Arc::new(WatchlistUseCases::new(
                decisions.watchlist.clone(),
                decisions.areas.clone(),
                decisions.cache.clone(),
                decisions.clock.clone(),
            )),
            menu: Arc::new(MenuUseCases::new(
                kitchen.store.clone(),
                kitchen.store.clone(),
                kitchen.clock.clone(),
            )),
            sales: Arc::new(SalesUseCases::new(
                kitchen.store.clone(),
                kitchen.store.clone(),
                kitchen.reader.clone(),
                kitchen.previews.clone(),
                kitchen.clock.clone(),
            )),
            production: Arc::new(ProductionUseCases::new(
                kitchen.store.clone(),
                kitchen.store.clone(),
                kitchen.production.clone(),
                kitchen.clock.clone(),
            )),
            assistant: Arc::new(OfflineAssistant),
            idempotency: Arc::new(IdempotencyUseCases::new(
                self.idempotency.clone(),
                self.auth.clock.clone(),
            )),
        }
    }

    #[must_use]
    pub fn state_of(&self, use_cases: UseCases) -> AppState {
        AppState::new(self.settings(), use_cases, Arc::new(self.readiness.clone()))
    }

    #[must_use]
    pub fn state(&self) -> AppState {
        self.state_of(self.use_cases())
    }
}
