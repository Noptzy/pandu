use pandu_domain::StorageError;
use pandu_domain::conversation::NewTurn;
use sea_orm::ActiveValue::Set;
use sea_orm::sea_query::Expr;
use sea_orm::{ColumnTrait, DatabaseTransaction, DbErr, EntityTrait, QueryFilter};

use super::conversation_mapper::{encode_map, encode_production};
use crate::db::entities::{
    assistant_conversation, assistant_step, assistant_turn, assistant_turn_approval,
};

pub struct TurnRecord {
    turn: assistant_turn::ActiveModel,
    steps: Vec<assistant_step::ActiveModel>,
    approvals: Vec<assistant_turn_approval::ActiveModel>,
    source: NewTurn,
}

impl TurnRecord {
    pub fn of(turn: &NewTurn) -> Result<Self, StorageError> {
        let production = if turn.production.is_empty() {
            None
        } else {
            Some(encode_production(&turn.production)?)
        };
        let steps = turn
            .steps
            .iter()
            .zip(1_i16..)
            .map(|(step, position)| assistant_step::ActiveModel {
                turn_id: Set(turn.id),
                position: Set(position),
                title: Set(step.title.clone()),
                status: Set(step.status.as_str().to_owned()),
                detail: Set(step.detail.clone()),
            })
            .collect();
        let approvals = turn
            .approvals
            .iter()
            .map(|id| assistant_turn_approval::ActiveModel {
                turn_id: Set(turn.id),
                approval_id: Set(*id),
            })
            .collect();
        Ok(Self {
            turn: assistant_turn::ActiveModel {
                id: Set(turn.id),
                conversation_id: Set(turn.conversation_id),
                question: Set(turn.question.clone()),
                answer: Set(turn.answer.clone()),
                mode: Set(turn.mode.as_str().to_owned()),
                map: Set(turn.map.as_ref().map(encode_map).transpose()?),
                production: Set(production),
                created_at: Set(turn.created_at.fixed_offset()),
            },
            steps,
            approvals,
            source: turn.clone(),
        })
    }
}

pub async fn insert_turn(unit: &DatabaseTransaction, record: &TurnRecord) -> Result<(), DbErr> {
    assistant_turn::Entity::insert(record.turn.clone())
        .exec_without_returning(unit)
        .await?;
    if !record.steps.is_empty() {
        assistant_step::Entity::insert_many(record.steps.clone())
            .exec_without_returning(unit)
            .await?;
    }
    if !record.approvals.is_empty() {
        assistant_turn_approval::Entity::insert_many(record.approvals.clone())
            .exec_without_returning(unit)
            .await?;
    }
    let at = record.source.created_at.fixed_offset();
    assistant_conversation::Entity::update_many()
        .col_expr(assistant_conversation::Column::UpdatedAt, Expr::value(at))
        .filter(assistant_conversation::Column::Id.eq(record.source.conversation_id))
        .exec(unit)
        .await?;
    Ok(())
}
