use chrono::{DateTime, NaiveDate, Utc};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowStatus {
    Valid,
    Invalid,
    Duplicate,
}

impl RowStatus {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Valid => "valid",
            Self::Invalid => "invalid",
            Self::Duplicate => "duplicate",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreviewRow {
    pub line: u32,
    pub date: Option<NaiveDate>,
    pub product_name: String,
    pub quantity: Option<u32>,
    pub revenue: Option<i64>,
    pub status: RowStatus,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ImportSummary {
    pub total: usize,
    pub valid: usize,
    pub invalid: usize,
    pub duplicate: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportPreview {
    pub token: String,
    pub rows: Vec<PreviewRow>,
    pub summary: ImportSummary,
    pub expires_at: DateTime<Utc>,
}

impl ImportSummary {
    #[must_use]
    pub fn of(rows: &[PreviewRow]) -> Self {
        let count = |status| rows.iter().filter(|row| row.status == status).count();
        Self {
            total: rows.len(),
            valid: count(RowStatus::Valid),
            invalid: count(RowStatus::Invalid),
            duplicate: count(RowStatus::Duplicate),
        }
    }
}
