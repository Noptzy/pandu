use pandu_domain::menu::MenuRepository;
use pandu_domain::ports::Clock;
use pandu_domain::production::ProductionRepository;
use pandu_domain::production::{ProductionPlan, WeightSetting};
use pandu_domain::sales::SaleRepository;

use crate::ServiceFuture;
use crate::auth::AuthenticatedOwner;
use crate::production::{
    GetPlanUseCase, GetPriorityUseCase, GetWeightsUseCase, PriorityReport, ProductionError,
    SetWeightsUseCase, WeightsInput,
};

pub type ProductionFuture<'a, T> = ServiceFuture<'a, T, ProductionError>;

pub trait ProductionCatalog: Send + Sync {
    fn weights<'a>(&'a self, owner: &'a AuthenticatedOwner) -> ProductionFuture<'a, WeightSetting>;

    fn set_weights<'a>(
        &'a self,
        owner: &'a AuthenticatedOwner,
        input: WeightsInput,
    ) -> ProductionFuture<'a, WeightSetting>;

    fn priority<'a>(
        &'a self,
        owner: &'a AuthenticatedOwner,
    ) -> ProductionFuture<'a, PriorityReport>;

    fn plan<'a>(
        &'a self,
        owner: &'a AuthenticatedOwner,
    ) -> ProductionFuture<'a, Option<ProductionPlan>>;
}

pub struct ProductionUseCases<M, S, R, C> {
    weights: GetWeightsUseCase<R>,
    set_weights: SetWeightsUseCase<R, C>,
    priority: GetPriorityUseCase<M, S, R, C>,
    plan: GetPlanUseCase<R>,
}

impl<M, S, R, C> ProductionUseCases<M, S, R, C>
where
    M: MenuRepository,
    S: SaleRepository,
    R: ProductionRepository + Clone,
    C: Clock + Clone,
{
    pub fn new(menu: M, sales: S, production: R, clock: C) -> Self {
        Self {
            weights: GetWeightsUseCase::new(production.clone()),
            set_weights: SetWeightsUseCase::new(production.clone(), clock.clone()),
            priority: GetPriorityUseCase::new(menu, sales, production.clone(), clock),
            plan: GetPlanUseCase::new(production),
        }
    }
}

impl<M, S, R, C> ProductionCatalog for ProductionUseCases<M, S, R, C>
where
    M: MenuRepository,
    S: SaleRepository,
    R: ProductionRepository,
    C: Clock,
{
    fn weights<'a>(&'a self, owner: &'a AuthenticatedOwner) -> ProductionFuture<'a, WeightSetting> {
        Box::pin(self.weights.execute(owner))
    }

    fn set_weights<'a>(
        &'a self,
        owner: &'a AuthenticatedOwner,
        input: WeightsInput,
    ) -> ProductionFuture<'a, WeightSetting> {
        Box::pin(self.set_weights.execute(owner, input))
    }

    fn priority<'a>(
        &'a self,
        owner: &'a AuthenticatedOwner,
    ) -> ProductionFuture<'a, PriorityReport> {
        Box::pin(self.priority.execute(owner))
    }

    fn plan<'a>(
        &'a self,
        owner: &'a AuthenticatedOwner,
    ) -> ProductionFuture<'a, Option<ProductionPlan>> {
        Box::pin(self.plan.execute(owner))
    }
}
