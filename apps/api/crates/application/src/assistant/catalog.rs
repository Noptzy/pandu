use std::pin::Pin;
use std::sync::Arc;

use pandu_domain::conversation::{ConversationRepository, ConversationSummary, StoredTurn};
use pandu_domain::ports::{Clock, RateLimiter};
use uuid::Uuid;

use crate::assistant::{
    AreaQueries, AssistantError, Caller, EventSink, ListConversationsUseCase, ModelClient,
    PrepareTurnUseCase, ReadConversationUseCase, RunTurnUseCase, ToolRegistry, Turn, TurnCommand,
};
use crate::auth::AuthenticatedOwner;

pub type AssistantFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

pub trait AssistantCatalog: Send + Sync {
    fn prepare(
        &self,
        caller: Caller,
        command: TurnCommand,
    ) -> AssistantFuture<'_, Result<Turn, AssistantError>>;

    fn run<'a>(&'a self, turn: &'a Turn, sink: &'a dyn EventSink) -> AssistantFuture<'a, ()>;

    fn conversations<'a>(
        &'a self,
        owner: &'a AuthenticatedOwner,
    ) -> AssistantFuture<'a, Result<Vec<ConversationSummary>, AssistantError>>;

    fn conversation<'a>(
        &'a self,
        owner: &'a AuthenticatedOwner,
        id: Uuid,
    ) -> AssistantFuture<'a, Result<Vec<StoredTurn>, AssistantError>>;
}

pub struct AssistantUseCases<M, R, L, C> {
    prepare: PrepareTurnUseCase<R, L, C>,
    run: RunTurnUseCase<M, R, C>,
    list: ListConversationsUseCase<R>,
    read: ReadConversationUseCase<R>,
}

impl<M, R, L, C> AssistantUseCases<M, R, L, C>
where
    M: ModelClient,
    R: ConversationRepository + Clone,
    L: RateLimiter,
    C: Clock + Clone,
{
    pub fn new(
        model: M,
        conversations: R,
        limiter: L,
        queries: Arc<dyn AreaQueries>,
        tools: ToolRegistry,
        clock: C,
    ) -> Self {
        Self {
            prepare: PrepareTurnUseCase::new(conversations.clone(), limiter, clock.clone()),
            list: ListConversationsUseCase::new(conversations.clone()),
            read: ReadConversationUseCase::new(conversations.clone()),
            run: RunTurnUseCase::new(model, conversations, queries, tools, clock),
        }
    }
}

impl<M, R, L, C> AssistantCatalog for AssistantUseCases<M, R, L, C>
where
    M: ModelClient,
    R: ConversationRepository,
    L: RateLimiter,
    C: Clock,
{
    fn prepare(
        &self,
        caller: Caller,
        command: TurnCommand,
    ) -> AssistantFuture<'_, Result<Turn, AssistantError>> {
        Box::pin(async move { self.prepare.execute(caller, command).await })
    }

    fn run<'a>(&'a self, turn: &'a Turn, sink: &'a dyn EventSink) -> AssistantFuture<'a, ()> {
        Box::pin(self.run.execute(turn, sink))
    }

    fn conversations<'a>(
        &'a self,
        owner: &'a AuthenticatedOwner,
    ) -> AssistantFuture<'a, Result<Vec<ConversationSummary>, AssistantError>> {
        Box::pin(self.list.execute(owner))
    }

    fn conversation<'a>(
        &'a self,
        owner: &'a AuthenticatedOwner,
        id: Uuid,
    ) -> AssistantFuture<'a, Result<Vec<StoredTurn>, AssistantError>> {
        Box::pin(self.read.execute(owner, id))
    }
}
