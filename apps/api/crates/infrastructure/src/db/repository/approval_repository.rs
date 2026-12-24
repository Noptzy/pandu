use pandu_domain::StorageError;
use pandu_domain::approval::{
    APPROVAL_LIST_LIMIT, ApprovalRecord, ApprovalRepository, StatusFilter,
};
use pandu_domain::approval::{Approval, ApprovalStatus};
use sea_orm::ActiveValue::Set;
use sea_orm::{
    ColumnTrait, DatabaseConnection, DatabaseTransaction, EntityTrait, QueryFilter, QueryOrder,
    QuerySelect, TransactionTrait,
};
use uuid::Uuid;

use super::approval_mapper::{to_active_model, to_record};
use super::user_names::user_names;
use crate::db::business_scope::{enter_business, in_business_tx};
use crate::db::entities::approval;
use crate::db::map_db_err::map_db_err;

const ALREADY_CHANGED: &str = "persetujuan berubah saat diputuskan";

#[derive(Clone)]
pub struct SeaOrmApprovalRepository {
    db: DatabaseConnection,
}

impl SeaOrmApprovalRepository {
    #[must_use]
    pub const fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

fn storage(error: &sea_orm::DbErr) -> StorageError {
    map_db_err(error)
}

impl ApprovalRepository for SeaOrmApprovalRepository {
    type Unit = DatabaseTransaction;

    async fn insert(&self, record: &ApprovalRecord) -> Result<(), StorageError> {
        let row = &to_active_model(record)?;
        in_business_tx(&self.db, record.approval.business_id(), |tx| async move {
            approval::Entity::insert(row.clone())
                .exec_without_returning(tx.as_ref())
                .await
        })
        .await
        .map(|_| ())
        .map_err(|error| storage(&error))
    }

    async fn list(
        &self,
        business_id: Uuid,
        filter: StatusFilter,
    ) -> Result<Vec<ApprovalRecord>, StorageError> {
        let pending = ApprovalStatus::Pending.as_str();
        let query = approval::Entity::find().filter(approval::Column::BusinessId.eq(business_id));
        let query = match filter {
            StatusFilter::All => query.order_by_desc(approval::Column::RequestedAt),
            StatusFilter::Pending => query
                .filter(approval::Column::Status.eq(pending))
                .order_by_desc(approval::Column::RequestedAt),
            StatusFilter::Decided => query
                .filter(approval::Column::Status.ne(pending))
                .order_by_desc(approval::Column::DecidedAt),
        };
        let query = &query
            .order_by_desc(approval::Column::Id)
            .limit(APPROVAL_LIST_LIMIT);
        let rows = in_business_tx(&self.db, business_id, |tx| async move {
            query.clone().all(tx.as_ref()).await
        })
        .await
        .map_err(|error| storage(&error))?;
        let names =
            user_names(&self.db, rows.iter().filter_map(|r| r.decided_by).collect()).await?;
        rows.into_iter()
            .map(|row| {
                let name = row.decided_by.and_then(|id| names.get(&id).cloned());
                to_record(row, name)
            })
            .collect()
    }

    async fn lock(
        &self,
        business_id: Uuid,
        id: Uuid,
    ) -> Result<Option<(DatabaseTransaction, ApprovalRecord)>, StorageError> {
        let unit = self.db.begin().await.map_err(|error| storage(&error))?;
        enter_business(&unit, business_id)
            .await
            .map_err(|error| storage(&error))?;
        let row = approval::Entity::find_by_id(id)
            .filter(approval::Column::BusinessId.eq(business_id))
            .lock_exclusive()
            .one(&unit)
            .await
            .map_err(|error| storage(&error))?;
        match row {
            Some(row) => Ok(Some((unit, to_record(row, None)?))),
            None => Ok(None),
        }
    }

    async fn decide(
        &self,
        unit: DatabaseTransaction,
        approval: &Approval,
    ) -> Result<Option<String>, StorageError> {
        let decision = approval.state().decision();
        let changes = approval::ActiveModel {
            status: Set(approval.status().as_str().to_owned()),
            decided_by: Set(decision.map(|d| d.decided_by)),
            decided_at: Set(decision.map(|d| d.decided_at.fixed_offset())),
            executed_at: Set(approval.state().executed_at().map(|at| at.fixed_offset())),
            ..Default::default()
        };
        let done = approval::Entity::update_many()
            .set(changes)
            .filter(approval::Column::Id.eq(approval.id()))
            .filter(approval::Column::BusinessId.eq(approval.business_id()))
            .filter(approval::Column::Status.eq(ApprovalStatus::Pending.as_str()))
            .exec(&unit)
            .await
            .map_err(|error| storage(&error))?;
        if done.rows_affected == 0 {
            return Err(StorageError::Corrupt(ALREADY_CHANGED.to_owned()));
        }
        let decided_by = decision.map(|d| d.decided_by);
        let mut names = user_names(&unit, decided_by.into_iter().collect()).await?;
        unit.commit().await.map_err(|error| storage(&error))?;
        Ok(decided_by.and_then(|id| names.remove(&id)))
    }
}
