use chrono::{DateTime, NaiveDate, Utc};
use pandu_application::sales::import::{ImportPreview, ImportSummary, PreviewRow};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ImportPreviewRequest {
    #[serde(default)]
    #[schema(required = true, example = "penjualan.csv")]
    pub file_name: String,
    #[serde(default)]
    #[schema(
        required = true,
        example = "dGFuZ2dhbCxwcm9kdWssanVtbGFoLHBlbmRhcGF0YW4K"
    )]
    pub content_base64: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ImportRowResponse {
    #[schema(example = 2)]
    pub line: u32,
    #[schema(nullable = true, example = "2026-12-16")]
    pub date: Option<NaiveDate>,
    #[schema(example = "Cappuccino")]
    pub product_name: String,
    #[schema(nullable = true, example = 12)]
    pub quantity: Option<u32>,
    #[schema(nullable = true, example = 288_000)]
    pub revenue: Option<i64>,
    #[schema(example = "valid")]
    pub status: String,
    #[schema(nullable = true)]
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
pub struct ImportSummaryResponse {
    pub total: usize,
    pub valid: usize,
    pub invalid: usize,
    pub duplicate: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ImportPreviewResponse {
    pub token: String,
    pub rows: Vec<ImportRowResponse>,
    pub summary: ImportSummaryResponse,
    pub expires_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ImportPreviewEnvelope {
    pub data: ImportPreviewResponse,
}

#[derive(Debug, Default, Deserialize, ToSchema)]
pub struct ImportCommitRequest {
    #[serde(default)]
    #[schema(required = true)]
    pub token: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
pub struct ImportedResponse {
    #[schema(example = 42)]
    pub imported: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
pub struct ImportedEnvelope {
    pub data: ImportedResponse,
}

impl From<&PreviewRow> for ImportRowResponse {
    fn from(row: &PreviewRow) -> Self {
        Self {
            line: row.line,
            date: row.date,
            product_name: row.product_name.clone(),
            quantity: row.quantity,
            revenue: row.revenue,
            status: row.status.as_str().to_owned(),
            reason: row.reason.clone(),
        }
    }
}

impl From<ImportSummary> for ImportSummaryResponse {
    fn from(summary: ImportSummary) -> Self {
        Self {
            total: summary.total,
            valid: summary.valid,
            invalid: summary.invalid,
            duplicate: summary.duplicate,
        }
    }
}

impl From<&ImportPreview> for ImportPreviewResponse {
    fn from(preview: &ImportPreview) -> Self {
        Self {
            token: preview.token.clone(),
            rows: preview.rows.iter().map(ImportRowResponse::from).collect(),
            summary: preview.summary.into(),
            expires_at: preview.expires_at,
        }
    }
}
