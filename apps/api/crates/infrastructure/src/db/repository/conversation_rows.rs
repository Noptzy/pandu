use std::collections::{HashMap, HashSet};

use pandu_domain::approval::ApprovalStatus;
use sea_orm::{
    ColumnTrait, DatabaseTransaction, DbErr, EntityTrait, JoinType, QueryFilter, QueryOrder,
    QuerySelect, RelationTrait,
};
use uuid::Uuid;

use crate::db::entities::{
    approval, assistant_conversation, assistant_step, assistant_turn, assistant_turn_approval,
};

pub struct LatestRows {
    pub conversations: Vec<assistant_conversation::Model>,
    pub titles: HashMap<Uuid, String>,
    pub waiting: HashSet<Uuid>,
}

pub struct TurnRows {
    pub turns: Vec<assistant_turn::Model>,
    pub steps: Vec<assistant_step::Model>,
    pub approvals: Vec<(Uuid, approval::Model)>,
}

pub async fn latest_rows(
    unit: &DatabaseTransaction,
    business_id: Uuid,
    limit: u64,
) -> Result<LatestRows, DbErr> {
    let conversations = assistant_conversation::Entity::find()
        .filter(assistant_conversation::Column::BusinessId.eq(business_id))
        .order_by_desc(assistant_conversation::Column::UpdatedAt)
        .order_by_desc(assistant_conversation::Column::Id)
        .limit(limit)
        .all(unit)
        .await?;
    let ids: Vec<Uuid> = conversations.iter().map(|row| row.id).collect();
    let titles = assistant_turn::Entity::find()
        .select_only()
        .column(assistant_turn::Column::ConversationId)
        .column(assistant_turn::Column::Question)
        .distinct_on([assistant_turn::Column::ConversationId])
        .filter(assistant_turn::Column::ConversationId.is_in(ids.clone()))
        .order_by_asc(assistant_turn::Column::ConversationId)
        .order_by_asc(assistant_turn::Column::CreatedAt)
        .order_by_asc(assistant_turn::Column::Id)
        .into_tuple::<(Uuid, String)>()
        .all(unit)
        .await?;
    let waiting = assistant_turn_approval::Entity::find()
        .select_only()
        .column(assistant_turn::Column::ConversationId)
        .join(
            JoinType::InnerJoin,
            assistant_turn_approval::Relation::Turn.def(),
        )
        .join(
            JoinType::InnerJoin,
            assistant_turn_approval::Relation::Approval.def(),
        )
        .filter(assistant_turn::Column::ConversationId.is_in(ids))
        .filter(approval::Column::BusinessId.eq(business_id))
        .filter(approval::Column::Status.eq(ApprovalStatus::Pending.as_str()))
        .into_tuple::<Uuid>()
        .all(unit)
        .await?;
    Ok(LatestRows {
        conversations,
        titles: titles.into_iter().collect(),
        waiting: waiting.into_iter().collect(),
    })
}

pub async fn turn_rows(
    unit: &DatabaseTransaction,
    business_id: Uuid,
    id: Uuid,
    limit: u64,
) -> Result<TurnRows, DbErr> {
    let mut turns = assistant_turn::Entity::find()
        .filter(assistant_turn::Column::ConversationId.eq(id))
        .order_by_desc(assistant_turn::Column::CreatedAt)
        .order_by_desc(assistant_turn::Column::Id)
        .limit(limit)
        .all(unit)
        .await?;
    turns.reverse();
    let ids: Vec<Uuid> = turns.iter().map(|row| row.id).collect();
    let steps = assistant_step::Entity::find()
        .filter(assistant_step::Column::TurnId.is_in(ids.clone()))
        .order_by_asc(assistant_step::Column::TurnId)
        .order_by_asc(assistant_step::Column::Position)
        .all(unit)
        .await?;
    let links = assistant_turn_approval::Entity::find()
        .find_also_related(approval::Entity)
        .filter(assistant_turn_approval::Column::TurnId.is_in(ids))
        .filter(approval::Column::BusinessId.eq(business_id))
        .order_by_asc(approval::Column::RequestedAt)
        .order_by_asc(approval::Column::Id)
        .all(unit)
        .await?;
    let approvals = links
        .into_iter()
        .filter_map(|(link, row)| row.map(|row| (link.turn_id, row)))
        .collect();
    Ok(TurnRows {
        turns,
        steps,
        approvals,
    })
}
