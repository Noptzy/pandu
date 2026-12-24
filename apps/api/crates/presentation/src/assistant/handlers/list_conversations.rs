use axum::{Extension, Json, extract::State};
use pandu_application::auth::AuthenticatedOwner;
use tracing::instrument;

use crate::assistant::dto::{ConversationListEnvelope, ConversationResponse};
use crate::assistant::examples;
use crate::problem::{ApiError, ServiceErrorResponses, UnauthorizedResponse};
use crate::state::AppState;

#[utoipa::path(
    get,
    path = "/assistant/conversations",
    operation_id = "listConversations",
    tag = "assistant",
    summary = "Percakapan dengan asisten milik usaha",
    description = "Daftar percakapan milik usaha yang sedang masuk, yang terakhir dipakai lebih dulu, paling banyak 20. Judulnya pertanyaan pertama. `waiting` bernilai true bila masih ada permintaan izin yang belum diputuskan.",
    security(("cookieAuth" = [])),
    responses(
        (status = 200, description = "Daftar percakapan.", body = ConversationListEnvelope, example = json!(examples::conversations())),
        UnauthorizedResponse,
        ServiceErrorResponses
    )
)]
#[instrument(skip_all, fields(user_id = %owner.user_id))]
pub async fn list_conversations(
    State(state): State<AppState>,
    Extension(owner): Extension<AuthenticatedOwner>,
) -> Result<Json<ConversationListEnvelope>, ApiError> {
    let found = state.assistant.conversations(&owner).await?;
    Ok(Json(ConversationListEnvelope {
        data: found.into_iter().map(ConversationResponse::from).collect(),
    }))
}
