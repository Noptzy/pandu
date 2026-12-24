use pandu_domain::watchlist::WatchlistRepository;
use uuid::Uuid;

use crate::auth::owner::AuthenticatedOwner;
use crate::watchlist::error::WatchlistError;

pub struct RemoveWatchlistUseCase<W> {
    watchlist: W,
}

impl<W: WatchlistRepository> RemoveWatchlistUseCase<W> {
    pub const fn new(watchlist: W) -> Self {
        Self { watchlist }
    }

    pub async fn execute(
        &self,
        owner: &AuthenticatedOwner,
        id: Uuid,
    ) -> Result<(), WatchlistError> {
        if self.watchlist.delete(owner.business_id, id).await? {
            Ok(())
        } else {
            Err(WatchlistError::NotFound)
        }
    }
}
