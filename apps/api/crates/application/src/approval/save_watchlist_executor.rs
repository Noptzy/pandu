use pandu_domain::approval::{ActionSummary, Actor, ApprovalAction, Detail};
use pandu_domain::area::{AreaRepository, Profile, ScoredArea};
use pandu_domain::ports::{Clock, ScoreCache};
use pandu_domain::watchlist::{SavedBy, WatchlistItem, WatchlistWriter};
use uuid::Uuid;

use super::action_executor::{ActionExecutor, ActionFailure};
use crate::watchlist::area_lookup::AreaLookup;
use crate::watchlist::profile_code::profile_label;

pub struct SaveWatchlistExecutor<W, R, C, K> {
    writer: W,
    areas: AreaLookup<R, C>,
    clock: K,
}

fn target(action: &ApprovalAction) -> Result<(u32, Profile), ActionFailure> {
    match action {
        ApprovalAction::SaveWatchlist { area_id, profile } => Ok((*area_id, *profile)),
        _ => Err(ActionFailure::Unavailable(action.kind())),
    }
}

fn summary(area: &ScoredArea, profile: Profile) -> ActionSummary {
    let label = profile_label(profile);
    let mut details = vec![
        Detail::new("Area", area.name.clone()),
        Detail::new("Jenis usaha", label),
        Detail::new("Skor", format!("{} dari 100", area.score)),
        Detail::new("Peringkat", format!("{} dari 30", area.rank.get())),
        Detail::new("Penilaian", area.verdict.label()),
    ];
    if let Some(reason) = area.facts.reasons.first() {
        details.push(Detail::new("Alasan", reason.clone()));
    }
    ActionSummary {
        title: format!("Simpan {} ke daftar incaran", area.name),
        description: format!("Skor {} untuk {}.", area.score, label.to_lowercase()),
        details,
    }
}

impl<W, R: AreaRepository, C: ScoreCache, K: Clock> SaveWatchlistExecutor<W, R, C, K> {
    pub const fn new(writer: W, repository: R, cache: C, clock: K) -> Self {
        Self {
            writer,
            areas: AreaLookup::new(repository, cache),
            clock,
        }
    }

    async fn area(&self, area_id: u32, profile: Profile) -> Result<ScoredArea, ActionFailure> {
        let board = self.areas.board(profile).await?;
        board
            .into_iter()
            .find(|area| u32::try_from(area.id) == Ok(area_id))
            .ok_or(ActionFailure::UnknownArea(area_id))
    }
}

impl<U, W, R, C, K> ActionExecutor<U> for SaveWatchlistExecutor<W, R, C, K>
where
    U: Send,
    W: WatchlistWriter<U>,
    R: AreaRepository,
    C: ScoreCache,
    K: Clock,
{
    async fn describe(
        &self,
        _business_id: Uuid,
        action: &ApprovalAction,
    ) -> Result<ActionSummary, ActionFailure> {
        let (area_id, profile) = target(action)?;
        let area = self.area(area_id, profile).await?;
        Ok(summary(&area, profile))
    }

    async fn execute(
        &self,
        unit: &mut U,
        actor: Actor,
        action: &ApprovalAction,
    ) -> Result<(), ActionFailure> {
        let (area_id, profile) = target(action)?;
        let item = WatchlistItem {
            id: Uuid::now_v7(),
            business_id: actor.business_id,
            area_id: i16::try_from(area_id).map_err(|_| ActionFailure::UnknownArea(area_id))?,
            profile,
            note: None,
            saved_by: SavedBy::Assistant,
            saved_by_user: actor.user_id,
            created_at: self.clock.now(),
        };
        self.writer.insert_within(unit, &item).await?;
        Ok(())
    }
}
