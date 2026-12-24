use std::time::Duration;

use axum::{
    Extension,
    extract::State,
    http::{HeaderMap, HeaderName, Method},
    response::{
        IntoResponse,
        sse::{KeepAlive, Sse},
    },
};
use pandu_application::assistant::Caller;
use tracing::instrument;

use crate::assistant::dto::AssistantMessageRequest;
use crate::assistant::examples;
use crate::assistant::stream::event_stream;
use crate::extract::{ApiJson, ClientIp};
use crate::middleware::Sessions;
use crate::problem::{
    ApiError, ConversationNotFoundResponse, ForbiddenResponse, InvalidMessageResponse,
    RateLimitedResponse, ServiceErrorResponses, UnsupportedMediaTypeResponse,
};
use crate::state::AppState;

const KEEP_ALIVE: Duration = Duration::from_secs(15);
const PROXY_BUFFERING: HeaderName = HeaderName::from_static("x-accel-buffering");

#[utoipa::path(
    post,
    path = "/assistant/messages",
    operation_id = "sendAssistantMessage",
    tag = "assistant",
    summary = "Kirim pesan ke asisten lokasi",
    description = "Jawaban berupa aliran Server-Sent Events. Urutan acara: `conversation` {conversationId}; `plan` {steps:[{id,title}]} (bisa dikirim ulang dengan langkah tambahan, selalu daftar lengkap); `step` {id,status: running|done|failed,detail,map: null | {mode: kopi|makan|kepadatan|null, select, compare}}; `production` {rows:[{name,unit,stock,dailySales,quantity}]} saat rencana produksi dihitung; `approval` {approvalId,kind,title,description,details} hanya untuk pemilik yang masuk; `signin` {title,description} saat pengunjung tanpa akun minta menyimpan; `answer` {text,mode: model|local}; `error` {message}. Tanpa masuk pun boleh dipakai, tetapi tidak ada yang bisa disimpan. Asisten tidak pernah mengubah data: menyimpan hanya lewat persetujuan di /approvals. Semua angka dihitung server. Dibatasi per alamat IP (pengunjung) atau per usaha (pemilik).",
    security((), ("cookieAuth" = [])),
    request_body = AssistantMessageRequest,
    responses(
        (status = 200, description = "Aliran acara asisten.", body = String, content_type = "text/event-stream", example = json!(examples::STREAM)),
        InvalidMessageResponse,
        ConversationNotFoundResponse,
        RateLimitedResponse,
        ForbiddenResponse,
        UnsupportedMediaTypeResponse,
        ServiceErrorResponses
    )
)]
#[instrument(skip_all)]
pub async fn send_assistant_message(
    State(state): State<AppState>,
    Extension(sessions): Extension<Sessions>,
    ClientIp(address): ClientIp,
    headers: HeaderMap,
    ApiJson(body): ApiJson<AssistantMessageRequest>,
) -> Result<impl IntoResponse, ApiError> {
    let caller = Caller {
        owner: sessions.owner(&Method::POST, &headers).await?,
        address,
    };
    let turn = state.assistant.prepare(caller, body.into()).await?;
    let events = Sse::new(event_stream(state.assistant, turn))
        .keep_alive(KeepAlive::new().interval(KEEP_ALIVE));
    Ok(([(PROXY_BUFFERING, "no")], events))
}
