use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::note::WatchlistNote;
use super::saved_by::SavedBy;
use crate::area::Profile;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WatchlistItem {
    pub id: Uuid,
    pub business_id: Uuid,
    pub area_id: i16,
    pub profile: Profile,
    pub note: Option<WatchlistNote>,
    pub saved_by: SavedBy,
    pub saved_by_user: Uuid,
    pub created_at: DateTime<Utc>,
}
