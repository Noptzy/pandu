use thiserror::Error;

pub const WATCHLIST_NOTE_MAX_LENGTH: usize = 200;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WatchlistNote(String);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum NoteError {
    #[error("catatan terlalu panjang")]
    TooLong,
    #[error("catatan berisi karakter yang tidak bisa ditampilkan")]
    ControlCharacter,
}

impl WatchlistNote {
    pub fn parse(raw: &str) -> Result<Option<Self>, NoteError> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Ok(None);
        }
        if trimmed.chars().any(char::is_control) {
            return Err(NoteError::ControlCharacter);
        }
        if trimmed.chars().count() > WATCHLIST_NOTE_MAX_LENGTH {
            return Err(NoteError::TooLong);
        }
        Ok(Some(Self(trimmed.to_owned())))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
