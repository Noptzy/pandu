use pandu_domain::area::{AreaRepository, Profile};
use pandu_domain::ports::{Clock, ScoreCache};
use pandu_domain::watchlist::{
    Insertion, NoteError, SavedBy, WatchlistEntry, WatchlistItem, WatchlistNote,
    WatchlistRepository,
};
use uuid::Uuid;

use crate::auth::owner::AuthenticatedOwner;
use crate::watchlist::area_lookup::AreaLookup;
use crate::watchlist::commands::AddWatchlistCommand;
use crate::watchlist::error::{InvalidItem, WatchlistError};
use crate::watchlist::profile_code::parse_profile_code;
use crate::watchlist::views::WatchlistView;

pub struct AddWatchlistUseCase<W, R, C, K> {
    watchlist: W,
    areas: AreaLookup<R, C>,
    clock: K,
}

struct Parsed {
    area_id: i16,
    profile: Profile,
    note: Option<WatchlistNote>,
}

fn parse(command: &AddWatchlistCommand) -> Result<Parsed, WatchlistError> {
    let area_id = command.area_id.and_then(|id| i16::try_from(id).ok());
    let profile = parse_profile_code(&command.profile);
    let note = command
        .note
        .as_deref()
        .map_or(Ok(None), WatchlistNote::parse)
        .map_err(|error| match error {
            NoteError::TooLong => InvalidItem::NoteTooLong,
            NoteError::ControlCharacter => InvalidItem::NoteControlCharacter,
        });
    match (area_id, profile, note) {
        (Some(area_id), Some(profile), Ok(note)) => Ok(Parsed {
            area_id,
            profile,
            note,
        }),
        (area_id, profile, note) => Err(WatchlistError::InvalidInput(
            [
                area_id.is_none().then_some(InvalidItem::UnknownArea),
                profile.is_none().then_some(InvalidItem::UnknownProfile),
                note.err(),
            ]
            .into_iter()
            .flatten()
            .collect(),
        )),
    }
}

impl<W, R, C, K> AddWatchlistUseCase<W, R, C, K>
where
    W: WatchlistRepository,
    R: AreaRepository,
    C: ScoreCache,
    K: Clock,
{
    pub const fn new(watchlist: W, repository: R, cache: C, clock: K) -> Self {
        Self {
            watchlist,
            areas: AreaLookup::new(repository, cache),
            clock,
        }
    }

    pub async fn execute(
        &self,
        owner: &AuthenticatedOwner,
        command: AddWatchlistCommand,
    ) -> Result<WatchlistView, WatchlistError> {
        let parsed = parse(&command)?;
        let board = self.areas.board(parsed.profile).await?;
        let area = board
            .iter()
            .find(|area| area.id == parsed.area_id)
            .ok_or_else(|| WatchlistError::InvalidInput(vec![InvalidItem::UnknownArea]))?;
        let item = WatchlistItem {
            id: Uuid::now_v7(),
            business_id: owner.business_id,
            area_id: parsed.area_id,
            profile: parsed.profile,
            note: parsed.note,
            saved_by: SavedBy::Owner,
            saved_by_user: owner.user_id,
            created_at: self.clock.now(),
        };
        match self.watchlist.insert(&item).await? {
            Insertion::Saved { saved_by_name } => Ok(WatchlistView::compose(
                &WatchlistEntry {
                    item,
                    saved_by_name,
                },
                area,
            )),
            Insertion::Duplicate => Err(WatchlistError::AlreadySaved),
        }
    }
}
