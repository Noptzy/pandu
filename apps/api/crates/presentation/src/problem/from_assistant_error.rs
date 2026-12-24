use pandu_application::assistant::{AssistantError, InvalidTurn};

use super::api_error::ApiError;
use super::details::FieldIssue;
use super::from_auth_error::storage_failure;

pub const CONVERSATION_NOT_FOUND: &str =
    "Percakapan tidak ditemukan. Muat ulang halaman lalu mulai percakapan baru.";

fn turn_issue(error: InvalidTurn) -> FieldIssue {
    let (location, code, detail) = match error {
        InvalidTurn::EmptyMessage => (
            "body.message",
            "MESSAGE_REQUIRED",
            "Tulis dulu pertanyaanmu.",
        ),
        InvalidTurn::MessageTooLong => (
            "body.message",
            "MESSAGE_TOO_LONG",
            "Pesan maksimal 500 karakter. Persingkat pertanyaanmu.",
        ),
        InvalidTurn::UnknownProfile => (
            "body.profile",
            "UNKNOWN_PROFILE",
            "Jenis usaha tidak dikenal. Pilih kopi atau makan.",
        ),
        InvalidTurn::BadConversation => (
            "body.conversationId",
            "CONVERSATION_INVALID",
            "Nomor percakapan tidak dikenali. Muat ulang halaman lalu coba lagi.",
        ),
    };
    FieldIssue::new(location, code, detail)
}

impl From<AssistantError> for ApiError {
    fn from(error: AssistantError) -> Self {
        match error {
            AssistantError::Invalid(invalid) => Self::invalid(turn_issue(invalid)),
            AssistantError::ConversationNotFound => Self::Missing(CONVERSATION_NOT_FOUND),
            AssistantError::RateLimited { retry_after } => Self::RateLimited(retry_after),
            AssistantError::Infrastructure(storage) => storage_failure(storage),
        }
    }
}
