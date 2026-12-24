use chrono::{DateTime, Utc};
use pandu_application::watchlist::WatchlistView;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use super::code::{BusinessProfileCode, SavedByCode};
use crate::area::dto::VerdictCode;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct WatchlistResponse {
    pub id: Uuid,
    #[schema(example = 15, minimum = 0)]
    pub area_id: i16,
    #[schema(example = "Kiaracondong")]
    pub area_name: String,
    pub profile: BusinessProfileCode,
    #[schema(example = 70, minimum = 0, maximum = 100)]
    pub score: u8,
    #[schema(example = 1, minimum = 1, maximum = 30)]
    pub rank: u8,
    pub verdict: VerdictCode,
    #[schema(nullable = true, example = "Dekat kampus")]
    pub note: Option<String>,
    pub saved_by: SavedByCode,
    #[schema(example = "Rani Lestari")]
    pub saved_by_name: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct WatchlistEnvelope {
    pub data: WatchlistResponse,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct WatchlistListEnvelope {
    pub data: Vec<WatchlistResponse>,
}

impl From<&WatchlistView> for WatchlistResponse {
    fn from(view: &WatchlistView) -> Self {
        Self {
            id: view.id,
            area_id: view.area_id,
            area_name: view.area_name.clone(),
            profile: view.profile.into(),
            score: view.score,
            rank: view.rank.get(),
            verdict: view.verdict.into(),
            note: view.note.clone(),
            saved_by: view.saved_by.into(),
            saved_by_name: view.saved_by_name.clone(),
            created_at: view.created_at,
        }
    }
}
