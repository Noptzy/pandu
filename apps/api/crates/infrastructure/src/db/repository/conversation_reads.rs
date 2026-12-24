use chrono::Utc;
use pandu_domain::StorageError;
use pandu_domain::conversation::{AnswerMode, ConversationSummary, StoredTurn};

use super::approval_mapper::to_record;
use super::conversation_mapper::{corrupt, decode_map, decode_production, to_step};
use super::conversation_rows::{LatestRows, TurnRows};

#[must_use]
pub fn summaries(mut rows: LatestRows) -> Vec<ConversationSummary> {
    rows.conversations
        .into_iter()
        .filter_map(|row| {
            Some(ConversationSummary {
                id: row.id,
                title: rows.titles.remove(&row.id)?,
                waiting: rows.waiting.contains(&row.id),
                updated_at: row.updated_at.with_timezone(&Utc),
            })
        })
        .collect()
}

pub fn stored_turns(rows: TurnRows) -> Result<Vec<StoredTurn>, StorageError> {
    let TurnRows {
        turns,
        steps,
        approvals,
    } = rows;
    turns
        .into_iter()
        .map(|turn| {
            let steps = steps
                .iter()
                .filter(|step| step.turn_id == turn.id)
                .cloned()
                .map(to_step)
                .collect::<Result<_, _>>()?;
            let approvals = approvals
                .iter()
                .filter(|(owner, _)| *owner == turn.id)
                .map(|(_, row)| to_record(row.clone(), None))
                .collect::<Result<_, _>>()?;
            Ok(StoredTurn {
                id: turn.id,
                question: turn.question,
                answer: turn.answer,
                mode: AnswerMode::parse(&turn.mode).ok_or_else(|| corrupt(()))?,
                steps,
                map: turn.map.map(decode_map).transpose()?,
                production: turn
                    .production
                    .map(decode_production)
                    .transpose()?
                    .unwrap_or_default(),
                approvals,
                created_at: turn.created_at.with_timezone(&Utc),
            })
        })
        .collect()
}
