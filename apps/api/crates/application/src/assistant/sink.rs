use std::pin::Pin;

use super::events::AssistantEvent;

pub type EmitFuture<'a> = Pin<Box<dyn Future<Output = ()> + Send + 'a>>;

pub trait EventSink: Send + Sync {
    fn emit(&self, event: AssistantEvent) -> EmitFuture<'_>;
}
