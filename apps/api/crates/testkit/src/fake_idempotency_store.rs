use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use chrono::{DateTime, Utc};
use pandu_domain::StorageError;
use pandu_domain::ports::{IdempotencyStore, KeptAnswer, KeptRequest, RequestTicket, StaleBefore};
use uuid::Uuid;

type Place = (Uuid, Uuid);

#[derive(Default)]
struct State {
    kept: Mutex<HashMap<Place, (KeptRequest, DateTime<Utc>)>>,
    next_failure: Mutex<Option<StorageError>>,
}

#[derive(Clone, Default)]
pub struct FakeIdempotencyStore {
    state: Arc<State>,
}

const fn place(ticket: &RequestTicket) -> Place {
    (ticket.business_id, ticket.key)
}

impl FakeIdempotencyStore {
    pub fn fail_next_with(&self, error: StorageError) {
        *self.state.next_failure.lock().expect("failure lock") = Some(error);
    }

    #[must_use]
    pub fn kept(&self, business_id: Uuid, key: Uuid) -> Option<KeptRequest> {
        let kept = self.state.kept.lock().expect("kept lock");
        kept.get(&(business_id, key))
            .map(|(request, _)| request.clone())
    }

    fn check(&self) -> Result<(), StorageError> {
        let failure = self.state.next_failure.lock().expect("failure lock").take();
        failure.map_or(Ok(()), Err)
    }

    fn insert_unless_kept(
        &self,
        ticket: &RequestTicket,
        now: DateTime<Utc>,
        stale: StaleBefore,
    ) -> Result<Option<KeptRequest>, StorageError> {
        self.check()?;
        let mut kept = self.state.kept.lock().expect("kept lock");
        kept.retain(|_, (request, since)| {
            *since > stale.answered && (request.answer.is_some() || *since > stale.unanswered)
        });
        if let Some((request, _)) = kept.get(&place(ticket)) {
            return Ok(Some(request.clone()));
        }
        let request = KeptRequest {
            request_hash: ticket.request_hash.clone(),
            answer: None,
        };
        kept.insert(place(ticket), (request, now));
        Ok(None)
    }

    fn answer(&self, ticket: &RequestTicket, answer: &KeptAnswer) -> Result<(), StorageError> {
        self.check()?;
        let mut kept = self.state.kept.lock().expect("kept lock");
        if let Some((request, _)) = kept.get_mut(&place(ticket)) {
            request.answer = Some(answer.clone());
        }
        Ok(())
    }

    fn drop_unanswered(&self, ticket: &RequestTicket) -> Result<(), StorageError> {
        self.check()?;
        let mut kept = self.state.kept.lock().expect("kept lock");
        if kept
            .get(&place(ticket))
            .is_some_and(|(request, _)| request.answer.is_none())
        {
            kept.remove(&place(ticket));
        }
        Ok(())
    }
}

impl IdempotencyStore for FakeIdempotencyStore {
    fn claim(
        &self,
        ticket: &RequestTicket,
        now: DateTime<Utc>,
        stale: StaleBefore,
    ) -> impl Future<Output = Result<Option<KeptRequest>, StorageError>> + Send {
        std::future::ready(self.insert_unless_kept(ticket, now, stale))
    }

    fn keep_answer(
        &self,
        ticket: &RequestTicket,
        answer: &KeptAnswer,
    ) -> impl Future<Output = Result<(), StorageError>> + Send {
        std::future::ready(self.answer(ticket, answer))
    }

    fn release(
        &self,
        ticket: &RequestTicket,
    ) -> impl Future<Output = Result<(), StorageError>> + Send {
        std::future::ready(self.drop_unanswered(ticket))
    }
}
