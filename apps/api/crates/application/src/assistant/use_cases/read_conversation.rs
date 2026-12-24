use pandu_domain::conversation::{CONVERSATION_TURN_LIMIT, ConversationRepository, StoredTurn};
use uuid::Uuid;

use crate::assistant::error::AssistantError;
use crate::auth::AuthenticatedOwner;

pub struct ReadConversationUseCase<R> {
    conversations: R,
}

impl<R: ConversationRepository> ReadConversationUseCase<R> {
    pub const fn new(conversations: R) -> Self {
        Self { conversations }
    }

    pub async fn execute(
        &self,
        owner: &AuthenticatedOwner,
        id: Uuid,
    ) -> Result<Vec<StoredTurn>, AssistantError> {
        if !self.conversations.exists(owner.business_id, id).await? {
            return Err(AssistantError::ConversationNotFound);
        }
        Ok(self
            .conversations
            .turns(owner.business_id, id, CONVERSATION_TURN_LIMIT)
            .await?)
    }
}
