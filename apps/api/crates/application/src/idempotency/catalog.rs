use chrono::TimeDelta;
use pandu_domain::ports::{
    Clock, IdempotencyStore, KeptAnswer, KeptRequest, RequestTicket, StaleBefore,
};

use super::error::IdempotencyError;
use crate::ServiceFuture;

pub const ANSWER_LIFETIME: TimeDelta = TimeDelta::hours(24);
pub const CLAIM_LEASE: TimeDelta = TimeDelta::minutes(2);

pub type IdempotencyFuture<'a, T> = ServiceFuture<'a, T, IdempotencyError>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Turn {
    First,
    Repeated(KeptAnswer),
}

pub trait IdempotencyCatalog: Send + Sync {
    fn begin<'a>(&'a self, ticket: &'a RequestTicket) -> IdempotencyFuture<'a, Turn>;

    fn finish<'a>(
        &'a self,
        ticket: &'a RequestTicket,
        answer: &'a KeptAnswer,
    ) -> IdempotencyFuture<'a, ()>;

    fn give_up<'a>(&'a self, ticket: &'a RequestTicket) -> IdempotencyFuture<'a, ()>;
}

pub struct IdempotencyUseCases<S, C> {
    store: S,
    clock: C,
}

impl<S: IdempotencyStore, C: Clock> IdempotencyUseCases<S, C> {
    pub const fn new(store: S, clock: C) -> Self {
        Self { store, clock }
    }

    async fn turn_of(&self, ticket: &RequestTicket) -> Result<Turn, IdempotencyError> {
        let now = self.clock.now();
        let stale = StaleBefore {
            answered: now - ANSWER_LIFETIME,
            unanswered: now - CLAIM_LEASE,
        };
        let kept = self.store.claim(ticket, now, stale).await?;
        kept.map_or(Ok(Turn::First), |kept| repeated(ticket, kept))
    }
}

fn repeated(ticket: &RequestTicket, kept: KeptRequest) -> Result<Turn, IdempotencyError> {
    if kept.request_hash != ticket.request_hash {
        return Err(IdempotencyError::KeyReused);
    }
    kept.answer
        .map(Turn::Repeated)
        .ok_or(IdempotencyError::StillRunning)
}

impl<S: IdempotencyStore, C: Clock> IdempotencyCatalog for IdempotencyUseCases<S, C> {
    fn begin<'a>(&'a self, ticket: &'a RequestTicket) -> IdempotencyFuture<'a, Turn> {
        Box::pin(self.turn_of(ticket))
    }

    fn finish<'a>(
        &'a self,
        ticket: &'a RequestTicket,
        answer: &'a KeptAnswer,
    ) -> IdempotencyFuture<'a, ()> {
        Box::pin(async move { Ok(self.store.keep_answer(ticket, answer).await?) })
    }

    fn give_up<'a>(&'a self, ticket: &'a RequestTicket) -> IdempotencyFuture<'a, ()> {
        Box::pin(async move { Ok(self.store.release(ticket).await?) })
    }
}
