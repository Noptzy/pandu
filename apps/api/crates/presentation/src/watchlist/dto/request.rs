use pandu_application::watchlist::AddWatchlistCommand;
use serde::Deserialize;
use utoipa::ToSchema;

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AddWatchlistRequest {
    #[serde(default)]
    #[schema(required = true, example = 15, minimum = 0, maximum = 32767)]
    pub area_id: Option<i32>,
    #[serde(default)]
    #[schema(required = true, example = "kopi", pattern = "^(kopi|makan)$")]
    pub profile: String,
    #[serde(default)]
    #[schema(nullable = true, example = "Dekat kampus", max_length = 200)]
    pub note: Option<String>,
}

impl From<AddWatchlistRequest> for AddWatchlistCommand {
    fn from(request: AddWatchlistRequest) -> Self {
        Self {
            area_id: request.area_id,
            profile: request.profile,
            note: request.note,
        }
    }
}
