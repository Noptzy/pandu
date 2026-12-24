use pandu_application::assistant::TurnCommand;
use serde::Deserialize;
use utoipa::ToSchema;

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AssistantMessageRequest {
    #[serde(default)]
    #[schema(
        required = true,
        min_length = 1,
        max_length = 500,
        example = "Bandingkan Coblong, Lengkong, dan Sukajadi untuk kedai kopi"
    )]
    pub message: String,
    #[serde(default)]
    #[schema(nullable = true, example = "5b0d7f7e-2f7a-4f4e-9a55-1f2c7e0a9b11")]
    pub conversation_id: Option<String>,
    #[serde(default)]
    #[schema(nullable = true, example = "kopi")]
    pub profile: Option<String>,
}

impl From<AssistantMessageRequest> for TurnCommand {
    fn from(request: AssistantMessageRequest) -> Self {
        Self {
            message: request.message,
            conversation_id: request.conversation_id,
            profile: request.profile,
        }
    }
}
