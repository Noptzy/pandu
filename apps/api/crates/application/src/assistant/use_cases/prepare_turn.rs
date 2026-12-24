use pandu_domain::area::Profile;
use pandu_domain::conversation::{ConversationRepository, PastTurn};
use pandu_domain::ports::{Admission, Clock, RateLimiter};
use uuid::Uuid;

use crate::assistant::error::{AssistantError, InvalidTurn};
use crate::assistant::limits::{HISTORY_TURNS, MESSAGE_MAX_CHARS, OWNER_LIMIT, VISITOR_LIMIT};
use crate::auth::AuthenticatedOwner;
use crate::watchlist::parse_profile_code;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TurnCommand {
    pub message: String,
    pub conversation_id: Option<String>,
    pub profile: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Caller {
    pub owner: Option<AuthenticatedOwner>,
    pub address: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Turn {
    pub conversation_id: Uuid,
    pub message: String,
    pub profile: Option<Profile>,
    pub owner: Option<AuthenticatedOwner>,
    pub history: Vec<PastTurn>,
}

pub struct PrepareTurnUseCase<R, L, C> {
    conversations: R,
    limiter: L,
    clock: C,
}

impl<R: ConversationRepository, L: RateLimiter, C: Clock> PrepareTurnUseCase<R, L, C> {
    pub const fn new(conversations: R, limiter: L, clock: C) -> Self {
        Self {
            conversations,
            limiter,
            clock,
        }
    }

    async fn admit(&self, caller: &Caller) -> Result<(), AssistantError> {
        let (limit, subject) = caller.owner.as_ref().map_or_else(
            || (VISITOR_LIMIT, caller.address.clone()),
            |owner| (OWNER_LIMIT, owner.business_id.to_string()),
        );
        match self.limiter.hit(&limit, &subject).await? {
            Admission::Allowed => Ok(()),
            Admission::Blocked { retry_after } => Err(AssistantError::RateLimited { retry_after }),
        }
    }

    pub async fn execute(
        &self,
        caller: Caller,
        command: TurnCommand,
    ) -> Result<Turn, AssistantError> {
        let message = command.message.trim();
        if message.is_empty() {
            return Err(InvalidTurn::EmptyMessage.into());
        }
        if message.chars().count() > MESSAGE_MAX_CHARS {
            return Err(InvalidTurn::MessageTooLong.into());
        }
        let profile = command
            .profile
            .as_deref()
            .map(|code| parse_profile_code(code).ok_or(InvalidTurn::UnknownProfile))
            .transpose()?;
        let requested = command
            .conversation_id
            .as_deref()
            .map(|raw| Uuid::parse_str(raw).map_err(|_| InvalidTurn::BadConversation))
            .transpose()?;
        self.admit(&caller).await?;
        let conversation_id = requested.unwrap_or_else(Uuid::now_v7);
        let mut history = Vec::new();
        if let Some(owner) = &caller.owner {
            let business = owner.business_id;
            if requested.is_none() {
                self.conversations
                    .create(business, conversation_id, self.clock.now())
                    .await?;
            } else if self.conversations.exists(business, conversation_id).await? {
                history = self
                    .conversations
                    .recent(business, conversation_id, HISTORY_TURNS)
                    .await?;
            } else {
                return Err(AssistantError::ConversationNotFound);
            }
        }
        Ok(Turn {
            conversation_id,
            message: message.to_owned(),
            profile,
            owner: caller.owner,
            history,
        })
    }
}
