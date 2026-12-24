use std::sync::Arc;

use pandu_application::UseCases;
use pandu_application::approval::{
    ActionExecutors, ApprovalCatalog, ApprovalUseCases, DeleteDuplicateSalesExecutor,
    SaveProductionPlanExecutor, SaveWatchlistExecutor,
};
use pandu_application::area::{AreaUseCases, MapUseCases};
use pandu_application::assistant::tools::{location_tools, production_tools};
use pandu_application::assistant::{
    ApprovalGate, AreaQueries, AreaQueryService, AssistantCatalog, AssistantUseCases, CatalogGate,
    KitchenQueries, KitchenQueryService,
};
use pandu_application::auth::{AuthPorts, AuthUseCases, RecoveryPorts, RecoveryUseCases};
use pandu_application::business::BusinessUseCases;
use pandu_application::idempotency::IdempotencyUseCases;
use pandu_application::menu::MenuUseCases;
use pandu_application::production::ProductionUseCases;
use pandu_application::sales::SalesUseCases;
use pandu_application::watchlist::WatchlistUseCases;
use pandu_infrastructure::auth::{OsTokenGenerator, SystemClock};
use pandu_infrastructure::files::SpreadsheetReader;

use crate::adapters::Adapters;

#[must_use]
pub fn use_cases(adapters: &Adapters) -> UseCases {
    let from = adapters.clone();
    let approvals = approvals(adapters);
    UseCases {
        areas: Arc::new(AreaUseCases::new(from.areas.clone(), from.scores.clone())),
        map: Arc::new(MapUseCases::new(from.points, from.shapes)),
        auth: Arc::new(AuthUseCases::new(AuthPorts {
            users: from.users.clone(),
            hasher: from.hasher.clone(),
            sessions: from.sessions.clone(),
            limiter: from.limiter.clone(),
            lockout: from.lockout.clone(),
            tokens: OsTokenGenerator,
            clock: SystemClock,
        })),
        recovery: Arc::new(RecoveryUseCases::new(RecoveryPorts {
            users: from.users,
            resets: from.resets,
            outbox: from.outbox,
            hasher: from.hasher,
            sessions: from.sessions.clone(),
            limiter: from.limiter,
            lockout: from.lockout,
            clock: SystemClock,
        })),
        business: Arc::new(BusinessUseCases::new(
            from.businesses,
            SystemClock,
            from.sessions,
        )),
        assistant: assistant(adapters, Arc::clone(&approvals)),
        approvals,
        idempotency: Arc::new(IdempotencyUseCases::new(from.idempotency, SystemClock)),
        watchlist: Arc::new(WatchlistUseCases::new(
            from.watchlist,
            from.areas,
            from.scores,
            SystemClock,
        )),
        menu: Arc::new(MenuUseCases::new(
            from.menu.clone(),
            from.sales.clone(),
            SystemClock,
        )),
        sales: Arc::new(SalesUseCases::new(
            from.menu.clone(),
            from.sales.clone(),
            SpreadsheetReader::new(),
            from.previews,
            SystemClock,
        )),
        production: Arc::new(ProductionUseCases::new(
            from.menu,
            from.sales,
            from.production,
            SystemClock,
        )),
    }
}

fn approvals(adapters: &Adapters) -> Arc<dyn ApprovalCatalog> {
    let from = adapters.clone();
    let executors = ActionExecutors {
        save_watchlist: SaveWatchlistExecutor::new(
            from.watchlist,
            from.areas,
            from.scores,
            SystemClock,
        ),
        save_production_plan: SaveProductionPlanExecutor::new(
            from.menu,
            from.production,
            SystemClock,
        ),
        delete_duplicate_sales: DeleteDuplicateSalesExecutor::new(from.sales),
    };
    Arc::new(ApprovalUseCases::new(
        from.approvals,
        executors,
        SystemClock,
    ))
}

fn assistant(
    adapters: &Adapters,
    approvals: Arc<dyn ApprovalCatalog>,
) -> Arc<dyn AssistantCatalog> {
    let from = adapters.clone();
    let areas: Arc<dyn AreaQueries> = Arc::new(AreaQueryService::new(from.areas, from.scores));
    let kitchen: Arc<dyn KitchenQueries> = Arc::new(KitchenQueryService::new(
        from.menu,
        from.sales,
        from.production,
        SystemClock,
    ));
    let gate: Arc<dyn ApprovalGate> = Arc::new(CatalogGate::new(approvals));
    let tools = production_tools(location_tools(&areas, Arc::clone(&gate)), &kitchen, &gate);
    Arc::new(AssistantUseCases::new(
        from.model,
        from.conversations,
        from.limiter,
        areas,
        tools,
        SystemClock,
    ))
}
