use std::future::ready;

use pandu_application::assistant::{
    AssistantCatalog, AssistantError, AssistantFuture, Caller, EventSink, Turn, TurnCommand,
};
use pandu_application::auth::AuthenticatedOwner;
use pandu_domain::StorageError;
use pandu_domain::conversation::{ConversationSummary, StoredTurn};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, Default)]
pub struct OfflineAssistant;

impl AssistantCatalog for OfflineAssistant {
    fn prepare(
        &self,
        _caller: Caller,
        _command: TurnCommand,
    ) -> AssistantFuture<'_, Result<Turn, AssistantError>> {
        Box::pin(ready(Err(StorageError::Unavailable.into())))
    }

    fn run<'a>(&'a self, _turn: &'a Turn, _sink: &'a dyn EventSink) -> AssistantFuture<'a, ()> {
        Box::pin(ready(()))
    }

    fn conversations<'a>(
        &'a self,
        _owner: &'a AuthenticatedOwner,
    ) -> AssistantFuture<'a, Result<Vec<ConversationSummary>, AssistantError>> {
        Box::pin(ready(Err(StorageError::Unavailable.into())))
    }

    fn conversation<'a>(
        &'a self,
        _owner: &'a AuthenticatedOwner,
        _id: Uuid,
    ) -> AssistantFuture<'a, Result<Vec<StoredTurn>, AssistantError>> {
        Box::pin(ready(Err(StorageError::Unavailable.into())))
    }
}
