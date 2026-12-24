use chrono::{DateTime, Utc};
use pandu_domain::area::{Profile, Rank, ScoredArea, Verdict};
use pandu_domain::watchlist::{SavedBy, WatchlistEntry};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WatchlistView {
    pub id: Uuid,
    pub area_id: i16,
    pub area_name: String,
    pub profile: Profile,
    pub score: u8,
    pub rank: Rank,
    pub verdict: Verdict,
    pub note: Option<String>,
    pub saved_by: SavedBy,
    pub saved_by_name: String,
    pub created_at: DateTime<Utc>,
}

impl WatchlistView {
    #[must_use]
    pub fn compose(entry: &WatchlistEntry, area: &ScoredArea) -> Self {
        let item = &entry.item;
        Self {
            id: item.id,
            area_id: item.area_id,
            area_name: area.name.clone(),
            profile: item.profile,
            score: area.score,
            rank: area.rank,
            verdict: area.verdict,
            note: item.note.as_ref().map(|note| note.as_str().to_owned()),
            saved_by: item.saved_by,
            saved_by_name: entry.saved_by_name.clone(),
            created_at: item.created_at,
        }
    }
}
