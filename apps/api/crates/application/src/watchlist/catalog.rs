use pandu_domain::area::AreaRepository;
use pandu_domain::ports::{Clock, ScoreCache};
use pandu_domain::watchlist::WatchlistRepository;
use uuid::Uuid;

use crate::ServiceFuture;
use crate::auth::AuthenticatedOwner;
use crate::watchlist::{
    AddWatchlistCommand, AddWatchlistUseCase, ListWatchlistUseCase, RemoveWatchlistUseCase,
    WatchlistError, WatchlistView,
};

pub type WatchlistFuture<'a, T> = ServiceFuture<'a, T, WatchlistError>;

pub trait WatchlistCatalog: Send + Sync {
    fn list<'a>(&'a self, owner: &'a AuthenticatedOwner)
    -> WatchlistFuture<'a, Vec<WatchlistView>>;

    fn add<'a>(
        &'a self,
        owner: &'a AuthenticatedOwner,
        command: AddWatchlistCommand,
    ) -> WatchlistFuture<'a, WatchlistView>;

    fn remove<'a>(&'a self, owner: &'a AuthenticatedOwner, id: Uuid) -> WatchlistFuture<'a, ()>;
}

pub struct WatchlistUseCases<W, R, C, K> {
    list: ListWatchlistUseCase<W, R, C>,
    add: AddWatchlistUseCase<W, R, C, K>,
    remove: RemoveWatchlistUseCase<W>,
}

impl<W, R, C, K> WatchlistUseCases<W, R, C, K>
where
    W: WatchlistRepository + Clone,
    R: AreaRepository + Clone,
    C: ScoreCache + Clone,
    K: Clock,
{
    pub fn new(watchlist: W, repository: R, cache: C, clock: K) -> Self {
        Self {
            list: ListWatchlistUseCase::new(watchlist.clone(), repository.clone(), cache.clone()),
            add: AddWatchlistUseCase::new(watchlist.clone(), repository, cache, clock),
            remove: RemoveWatchlistUseCase::new(watchlist),
        }
    }
}

impl<W, R, C, K> WatchlistCatalog for WatchlistUseCases<W, R, C, K>
where
    W: WatchlistRepository,
    R: AreaRepository,
    C: ScoreCache,
    K: Clock,
{
    fn list<'a>(
        &'a self,
        owner: &'a AuthenticatedOwner,
    ) -> WatchlistFuture<'a, Vec<WatchlistView>> {
        Box::pin(self.list.execute(owner))
    }

    fn add<'a>(
        &'a self,
        owner: &'a AuthenticatedOwner,
        command: AddWatchlistCommand,
    ) -> WatchlistFuture<'a, WatchlistView> {
        Box::pin(self.add.execute(owner, command))
    }

    fn remove<'a>(&'a self, owner: &'a AuthenticatedOwner, id: Uuid) -> WatchlistFuture<'a, ()> {
        Box::pin(self.remove.execute(owner, id))
    }
}
