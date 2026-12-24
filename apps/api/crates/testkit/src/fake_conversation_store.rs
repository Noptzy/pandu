use std::cmp::Reverse;
use std::future::ready;
use std::sync::{Arc, Mutex};

use chrono::{DateTime, Utc};
use pandu_domain::StorageError;
use pandu_domain::conversation::{
    ConversationRepository, ConversationSummary, NewTurn, PastTurn, StoredTurn,
};
use uuid::Uuid;

#[derive(Default)]
struct State {
    conversations: Mutex<Vec<(Uuid, Uuid)>>,
    turns: Mutex<Vec<NewTurn>>,
    failure: Mutex<Option<StorageError>>,
    append_failure: Mutex<Option<StorageError>>,
}

#[derive(Clone, Default)]
pub struct FakeConversationStore {
    state: Arc<State>,
}

impl FakeConversationStore {
    pub fn fail_with(&self, error: StorageError) {
        *self.state.failure.lock().expect("failure lock") = Some(error);
    }

    pub fn fail_appends_with(&self, error: StorageError) {
        *self.state.append_failure.lock().expect("failure lock") = Some(error);
    }

    #[must_use]
    pub fn conversations(&self) -> Vec<(Uuid, Uuid)> {
        self.state
            .conversations
            .lock()
            .expect("conversations lock")
            .clone()
    }

    #[must_use]
    pub fn turns(&self) -> Vec<NewTurn> {
        self.state.turns.lock().expect("turns lock").clone()
    }

    fn check(&self) -> Result<(), StorageError> {
        let failure = self.state.failure.lock().expect("failure lock").clone();
        failure.map_or(Ok(()), Err)
    }

    fn owns(&self, business_id: Uuid, id: Uuid) -> bool {
        self.conversations().contains(&(business_id, id))
    }

    fn past(&self, business_id: Uuid, id: Uuid, limit: u64) -> Vec<PastTurn> {
        if !self.owns(business_id, id) {
            return Vec::new();
        }
        let turns: Vec<PastTurn> = self
            .turns()
            .into_iter()
            .filter(|turn| turn.conversation_id == id)
            .map(|turn| PastTurn {
                question: turn.question,
                answer: turn.answer,
            })
            .collect();
        let kept = usize::try_from(limit).unwrap_or(usize::MAX);
        turns[turns.len().saturating_sub(kept)..].to_vec()
    }

    fn summaries(&self, business_id: Uuid) -> Vec<ConversationSummary> {
        let turns = self.turns();
        let mut found: Vec<ConversationSummary> = self
            .conversations()
            .into_iter()
            .filter(|(owner, _)| *owner == business_id)
            .filter_map(|(_, id)| {
                let mut asked = turns.iter().filter(|turn| turn.conversation_id == id);
                let first = asked.next()?;
                Some(ConversationSummary {
                    id,
                    title: first.question.clone(),
                    waiting: false,
                    updated_at: asked.next_back().unwrap_or(first).created_at,
                })
            })
            .collect();
        found.sort_by_key(|summary| Reverse(summary.updated_at));
        found
    }

    fn stored(&self, business_id: Uuid, id: Uuid) -> Vec<StoredTurn> {
        if !self.owns(business_id, id) {
            return Vec::new();
        }
        self.turns()
            .into_iter()
            .filter(|turn| turn.conversation_id == id)
            .map(|turn| StoredTurn {
                id: turn.id,
                question: turn.question,
                answer: turn.answer,
                mode: turn.mode,
                steps: turn.steps,
                map: turn.map,
                production: turn.production,
                approvals: Vec::new(),
                created_at: turn.created_at,
            })
            .collect()
    }

    fn store(&self, turn: &NewTurn) -> Result<(), StorageError> {
        self.check()?;
        let failure = self
            .state
            .append_failure
            .lock()
            .expect("failure lock")
            .clone();
        if let Some(error) = failure {
            return Err(error);
        }
        self.state
            .turns
            .lock()
            .expect("turns lock")
            .push(turn.clone());
        Ok(())
    }
}

impl ConversationRepository for FakeConversationStore {
    fn create(
        &self,
        business_id: Uuid,
        id: Uuid,
        _at: DateTime<Utc>,
    ) -> impl Future<Output = Result<(), StorageError>> + Send {
        ready(self.check().map(|()| {
            self.state
                .conversations
                .lock()
                .expect("conversations lock")
                .push((business_id, id));
        }))
    }

    fn exists(
        &self,
        business_id: Uuid,
        id: Uuid,
    ) -> impl Future<Output = Result<bool, StorageError>> + Send {
        ready(self.check().map(|()| self.owns(business_id, id)))
    }

    fn recent(
        &self,
        business_id: Uuid,
        id: Uuid,
        limit: u64,
    ) -> impl Future<Output = Result<Vec<PastTurn>, StorageError>> + Send {
        ready(self.check().map(|()| self.past(business_id, id, limit)))
    }

    fn latest(
        &self,
        business_id: Uuid,
        limit: u64,
    ) -> impl Future<Output = Result<Vec<ConversationSummary>, StorageError>> + Send {
        let kept = usize::try_from(limit).unwrap_or(usize::MAX);
        ready(self.check().map(|()| {
            let mut found = self.summaries(business_id);
            found.truncate(kept);
            found
        }))
    }

    fn turns(
        &self,
        business_id: Uuid,
        id: Uuid,
        _limit: u64,
    ) -> impl Future<Output = Result<Vec<StoredTurn>, StorageError>> + Send {
        ready(self.check().map(|()| self.stored(business_id, id)))
    }

    fn append(
        &self,
        _business_id: Uuid,
        turn: &NewTurn,
    ) -> impl Future<Output = Result<(), StorageError>> + Send {
        ready(self.store(turn))
    }
}
