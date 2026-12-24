use std::pin::Pin;

use pandu_domain::menu::MenuRepository;
use pandu_domain::ports::Clock;
use pandu_domain::production::ProductionRepository;
use pandu_domain::sales::SaleRepository;
use uuid::Uuid;

use super::tool_error::ToolError;
use crate::auth::owner::AuthenticatedOwner;
use crate::production::{GetPriorityUseCase, PriorityReport};
use crate::sales::{CurrentDuplicateSaleIdsUseCase, SalesDigest, SalesDigestUseCase};

pub type KitchenFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, ToolError>> + Send + 'a>>;

pub trait KitchenQueries: Send + Sync {
    fn priority<'a>(&'a self, owner: &'a AuthenticatedOwner) -> KitchenFuture<'a, PriorityReport>;

    fn sales<'a>(&'a self, owner: &'a AuthenticatedOwner) -> KitchenFuture<'a, SalesDigest>;

    fn duplicate_ids<'a>(&'a self, owner: &'a AuthenticatedOwner) -> KitchenFuture<'a, Vec<Uuid>>;
}

pub struct KitchenQueryService<M, S, R, C> {
    priority: GetPriorityUseCase<M, S, R, C>,
    digest: SalesDigestUseCase<M, S, C>,
    duplicates: CurrentDuplicateSaleIdsUseCase<S>,
}

impl<M, S, R, C> KitchenQueryService<M, S, R, C>
where
    M: MenuRepository + Clone,
    S: SaleRepository + Clone,
    R: ProductionRepository,
    C: Clock + Clone,
{
    pub fn new(menu: M, sales: S, production: R, clock: C) -> Self {
        Self {
            priority: GetPriorityUseCase::new(
                menu.clone(),
                sales.clone(),
                production,
                clock.clone(),
            ),
            digest: SalesDigestUseCase::new(menu, sales.clone(), clock),
            duplicates: CurrentDuplicateSaleIdsUseCase::new(sales),
        }
    }
}

impl<M, S, R, C> KitchenQueries for KitchenQueryService<M, S, R, C>
where
    M: MenuRepository,
    S: SaleRepository,
    R: ProductionRepository,
    C: Clock,
{
    fn priority<'a>(&'a self, owner: &'a AuthenticatedOwner) -> KitchenFuture<'a, PriorityReport> {
        Box::pin(async move { Ok(self.priority.execute(owner).await?) })
    }

    fn sales<'a>(&'a self, owner: &'a AuthenticatedOwner) -> KitchenFuture<'a, SalesDigest> {
        Box::pin(async move { Ok(self.digest.execute(owner).await?) })
    }

    fn duplicate_ids<'a>(&'a self, owner: &'a AuthenticatedOwner) -> KitchenFuture<'a, Vec<Uuid>> {
        Box::pin(async move { Ok(self.duplicates.execute(owner.business_id).await?) })
    }
}
