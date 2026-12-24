use chrono::{DateTime, Utc};
use pandu_application::approval::ApprovalView;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use super::code::{ActionKindCode, ApprovalStatusCode};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct DetailResponse {
    #[schema(example = "Area")]
    pub label: String,
    #[schema(example = "Coblong")]
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ApprovalResponse {
    pub id: Uuid,
    pub kind: ActionKindCode,
    pub status: ApprovalStatusCode,
    #[schema(example = "Simpan Coblong ke daftar incaran")]
    pub title: String,
    #[schema(example = "Coblong akan masuk daftar incaran untuk kedai kopi setelah kamu setuju")]
    pub description: String,
    pub details: Vec<DetailResponse>,
    pub requested_at: DateTime<Utc>,
    #[schema(nullable = true)]
    pub decided_at: Option<DateTime<Utc>>,
    #[schema(nullable = true, example = "Rani Lestari")]
    pub decided_by_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ApprovalEnvelope {
    pub data: ApprovalResponse,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ApprovalListEnvelope {
    pub data: Vec<ApprovalResponse>,
}

impl From<&ApprovalView> for ApprovalResponse {
    fn from(view: &ApprovalView) -> Self {
        Self {
            id: view.id,
            kind: view.kind.into(),
            status: view.status.into(),
            title: view.title.clone(),
            description: view.description.clone(),
            details: view
                .details
                .iter()
                .map(|detail| DetailResponse {
                    label: detail.label.clone(),
                    value: detail.value.clone(),
                })
                .collect(),
            requested_at: view.requested_at,
            decided_at: view.decided_at,
            decided_by_name: view.decided_by_name.clone(),
        }
    }
}
