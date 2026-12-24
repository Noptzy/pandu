use std::sync::Arc;

use pandu_application::approval::ApprovalCatalog;
use pandu_application::area::AreaCatalog;
use pandu_application::assistant::AssistantCatalog;
use pandu_application::auth::{AuthCatalog, RecoveryCatalog};
use pandu_application::business::BusinessCatalog;
use pandu_application::idempotency::IdempotencyCatalog;
use pandu_application::menu::MenuCatalog;
use pandu_application::production::ProductionCatalog;
use pandu_application::sales::SalesCatalog;
use pandu_application::watchlist::WatchlistCatalog;
use pandu_application::{ReadinessProbe, UseCases};

use crate::map::MapDocuments;
use crate::web_settings::WebSettings;

#[derive(Clone)]
pub struct AppState {
    pub expose_docs: bool,
    pub public_origin: Arc<str>,
    pub cookie_secure: bool,
    pub areas: Arc<dyn AreaCatalog>,
    pub map: Arc<MapDocuments>,
    pub auth: Arc<dyn AuthCatalog>,
    pub recovery: Arc<dyn RecoveryCatalog>,
    pub business: Arc<dyn BusinessCatalog>,
    pub approvals: Arc<dyn ApprovalCatalog>,
    pub watchlist: Arc<dyn WatchlistCatalog>,
    pub menu: Arc<dyn MenuCatalog>,
    pub sales: Arc<dyn SalesCatalog>,
    pub production: Arc<dyn ProductionCatalog>,
    pub assistant: Arc<dyn AssistantCatalog>,
    pub idempotency: Arc<dyn IdempotencyCatalog>,
    pub readiness: Arc<dyn ReadinessProbe>,
}

impl AppState {
    #[must_use]
    pub fn new(
        settings: WebSettings,
        use_cases: UseCases,
        readiness: Arc<dyn ReadinessProbe>,
    ) -> Self {
        Self {
            expose_docs: settings.expose_docs,
            public_origin: Arc::from(settings.public_origin),
            cookie_secure: settings.cookie_secure,
            areas: use_cases.areas,
            map: Arc::new(MapDocuments::new(use_cases.map)),
            auth: use_cases.auth,
            recovery: use_cases.recovery,
            business: use_cases.business,
            approvals: use_cases.approvals,
            watchlist: use_cases.watchlist,
            menu: use_cases.menu,
            sales: use_cases.sales,
            production: use_cases.production,
            assistant: use_cases.assistant,
            idempotency: use_cases.idempotency,
            readiness,
        }
    }
}
