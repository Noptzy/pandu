use pandu_domain::conversation::{
    CONVERSATION_LIST_LIMIT, ConversationRepository, ConversationSummary,
};

use crate::assistant::error::AssistantError;
use crate::auth::AuthenticatedOwner;

pub struct ListConversationsUseCase<R> {
    conversations: R,
}

impl<R: ConversationRepository> ListConversationsUseCase<R> {
    pub const fn new(conversations: R) -> Self {
        Self { conversations }
    }

    pub async fn execute(
        &self,
        owner: &AuthenticatedOwner,
    ) -> Result<Vec<ConversationSummary>, AssistantError> {
        Ok(self
            .conversations
            .latest(owner.business_id, CONVERSATION_LIST_LIMIT)
            .await?)
    }
}
