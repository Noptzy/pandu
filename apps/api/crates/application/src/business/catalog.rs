use pandu_domain::business::BusinessRepository;
use pandu_domain::ports::Clock;
use pandu_domain::session::SessionStore;

use crate::ServiceFuture;
use crate::auth::AuthenticatedOwner;
use crate::business::{
    BusinessError, BusinessView, DeleteBusinessCommand, DeleteBusinessUseCase, GetBusinessUseCase,
    UpdateBusinessCommand, UpdateBusinessUseCase,
};

pub type BusinessFuture<'a, T> = ServiceFuture<'a, T, BusinessError>;

pub trait BusinessCatalog: Send + Sync {
    fn get<'a>(&'a self, owner: &'a AuthenticatedOwner) -> BusinessFuture<'a, BusinessView>;

    fn update<'a>(
        &'a self,
        owner: &'a AuthenticatedOwner,
        command: UpdateBusinessCommand,
    ) -> BusinessFuture<'a, BusinessView>;

    fn delete<'a>(
        &'a self,
        owner: &'a AuthenticatedOwner,
        command: DeleteBusinessCommand,
    ) -> BusinessFuture<'a, ()>;
}

pub struct BusinessUseCases<B, C, S> {
    get: GetBusinessUseCase<B>,
    update: UpdateBusinessUseCase<B, C>,
    delete: DeleteBusinessUseCase<B, S>,
}

impl<B: BusinessRepository + Clone, C: Clock, S: SessionStore> BusinessUseCases<B, C, S> {
    pub fn new(businesses: B, clock: C, sessions: S) -> Self {
        Self {
            get: GetBusinessUseCase::new(businesses.clone()),
            update: UpdateBusinessUseCase::new(businesses.clone(), clock),
            delete: DeleteBusinessUseCase::new(businesses, sessions),
        }
    }
}

impl<B: BusinessRepository, C: Clock, S: SessionStore> BusinessCatalog
    for BusinessUseCases<B, C, S>
{
    fn get<'a>(&'a self, owner: &'a AuthenticatedOwner) -> BusinessFuture<'a, BusinessView> {
        Box::pin(self.get.execute(owner))
    }

    fn update<'a>(
        &'a self,
        owner: &'a AuthenticatedOwner,
        command: UpdateBusinessCommand,
    ) -> BusinessFuture<'a, BusinessView> {
        Box::pin(self.update.execute(owner, command))
    }

    fn delete<'a>(
        &'a self,
        owner: &'a AuthenticatedOwner,
        command: DeleteBusinessCommand,
    ) -> BusinessFuture<'a, ()> {
        Box::pin(self.delete.execute(owner, command))
    }
}
