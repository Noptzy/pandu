use std::sync::Arc;

use crate::approval::ApprovalCatalog;
use crate::area::{AreaCatalog, MapCatalog};
use crate::assistant::AssistantCatalog;
use crate::auth::{AuthCatalog, RecoveryCatalog};
use crate::business::BusinessCatalog;
use crate::idempotency::IdempotencyCatalog;
use crate::menu::MenuCatalog;
use crate::production::ProductionCatalog;
use crate::sales::SalesCatalog;
use crate::watchlist::WatchlistCatalog;

#[derive(Clone)]
pub struct UseCases {
    pub areas: Arc<dyn AreaCatalog>,
    pub map: Arc<dyn MapCatalog>,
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
}
