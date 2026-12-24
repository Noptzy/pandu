#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddWatchlistCommand {
    pub area_id: Option<i32>,
    pub profile: String,
    pub note: Option<String>,
}
