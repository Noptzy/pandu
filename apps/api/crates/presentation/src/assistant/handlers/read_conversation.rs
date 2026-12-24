use axum::{Extension, Json, extract::State};
use pandu_application::auth::AuthenticatedOwner;
use tracing::instrument;
use uuid::Uuid;

use crate::assistant::dto::{ConversationTurnsEnvelope, TurnResponse};
use crate::assistant::examples;
use crate::extract::ApiPath;
use crate::problem::{
    ApiError, CONVERSATION_NOT_FOUND, ConversationNotFoundResponse, ServiceErrorResponses,
    UnauthorizedResponse,
};
use crate::state::AppState;

#[utoipa::path(
    get,
    path = "/assistant/conversations/{id}",
    operation_id = "readConversation",
    tag = "assistant",
    summary = "Isi satu percakapan",
    description = "Tanya jawab di satu percakapan, dari yang paling lama, paling banyak 50 yang terbaru. Tiap jawaban membawa langkah yang dijalankan, wilayah yang ditandai di peta, tabel produksi saat itu, dan permintaan izinnya.",
    security(("cookieAuth" = [])),
    params(("id" = Uuid, Path, description = "Nomor percakapan.", example = "5b0d7f7e-2f7a-4f4e-9a55-1f2c7e0a9b11")),
    responses(
        (status = 200, description = "Isi percakapan.", body = ConversationTurnsEnvelope, example = json!(examples::turns())),
        ConversationNotFoundResponse,
        UnauthorizedResponse,
        ServiceErrorResponses
    )
)]
#[instrument(skip_all, fields(user_id = %owner.user_id))]
pub async fn read_conversation(
    State(state): State<AppState>,
    Extension(owner): Extension<AuthenticatedOwner>,
    ApiPath(raw_id): ApiPath<String>,
) -> Result<Json<ConversationTurnsEnvelope>, ApiError> {
    let id = Uuid::parse_str(&raw_id).map_err(|_| ApiError::Missing(CONVERSATION_NOT_FOUND))?;
    let turns = state.assistant.conversation(&owner, id).await?;
    Ok(Json(ConversationTurnsEnvelope {
        data: turns.into_iter().map(TurnResponse::from).collect(),
    }))
}
