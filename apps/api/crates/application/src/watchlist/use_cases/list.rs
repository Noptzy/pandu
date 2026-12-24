use std::collections::HashMap;

use pandu_domain::StorageError;
use pandu_domain::area::{AreaRepository, Profile, ScoredArea};
use pandu_domain::ports::ScoreCache;
use pandu_domain::watchlist::{WatchlistEntry, WatchlistRepository};

use crate::auth::owner::AuthenticatedOwner;
use crate::watchlist::area_lookup::AreaLookup;
use crate::watchlist::error::WatchlistError;
use crate::watchlist::views::WatchlistView;

pub struct ListWatchlistUseCase<W, R, C> {
    watchlist: W,
    areas: AreaLookup<R, C>,
}

fn view(
    entry: &WatchlistEntry,
    boards: &HashMap<Profile, Vec<ScoredArea>>,
) -> Result<WatchlistView, StorageError> {
    boards
        .get(&entry.item.profile)
        .and_then(|board| board.iter().find(|area| area.id == entry.item.area_id))
        .map(|area| WatchlistView::compose(entry, area))
        .ok_or_else(|| {
            StorageError::Corrupt(format!(
                "incaran pada area {} tak dikenal",
                entry.item.area_id
            ))
        })
}

impl<W: WatchlistRepository, R: AreaRepository, C: ScoreCache> ListWatchlistUseCase<W, R, C> {
    pub const fn new(watchlist: W, repository: R, cache: C) -> Self {
        Self {
            watchlist,
            areas: AreaLookup::new(repository, cache),
        }
    }

    pub async fn execute(
        &self,
        owner: &AuthenticatedOwner,
    ) -> Result<Vec<WatchlistView>, WatchlistError> {
        let entries = self.watchlist.list(owner.business_id).await?;
        let mut boards = HashMap::new();
        for profile in Profile::ALL {
            if entries.iter().any(|entry| entry.item.profile == profile) {
                boards.insert(profile, self.areas.board(profile).await?);
            }
        }
        Ok(entries
            .iter()
            .map(|entry| view(entry, &boards))
            .collect::<Result<_, _>>()?)
    }
}
