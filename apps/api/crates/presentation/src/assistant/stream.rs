use std::convert::Infallible;
use std::future::ready;
use std::sync::Arc;

use axum::response::sse::Event;
use futures::stream::{self, Stream, StreamExt};
use pandu_application::assistant::{AssistantCatalog, AssistantEvent, EmitFuture, EventSink, Turn};
use tokio::sync::mpsc;

use super::dto::event::sse_event;

const BUFFERED_EVENTS: usize = 32;

pub struct ChannelSink {
    sender: mpsc::Sender<AssistantEvent>,
}

impl EventSink for ChannelSink {
    fn emit(&self, event: AssistantEvent) -> EmitFuture<'_> {
        Box::pin(async move {
            if self.sender.send(event).await.is_err() {
                tracing::debug!("penerima aliran asisten sudah pergi");
            }
        })
    }
}

pub fn event_stream(
    catalog: Arc<dyn AssistantCatalog>,
    turn: Turn,
) -> impl Stream<Item = Result<Event, Infallible>> + Send + 'static {
    let (sender, receiver) = mpsc::channel(BUFFERED_EVENTS);
    let events = stream::unfold(receiver, |mut receiver| async move {
        receiver.recv().await.map(|event| (event, receiver))
    });
    let work = async move {
        let sink = ChannelSink { sender };
        catalog.run(&turn, &sink).await;
    };
    let driver = stream::once(work).filter_map(|()| ready(None::<AssistantEvent>));
    stream::select(events, driver).map(|event| Ok(sse_event(&event)))
}
