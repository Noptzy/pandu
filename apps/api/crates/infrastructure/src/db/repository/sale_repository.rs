use chrono::NaiveDate;
use pandu_domain::StorageError;
use pandu_domain::production::DailyUnits;
use pandu_domain::sales::{
    REDUNDANT_ROW_LIMIT, Sale, SaleFacts, SaleRange, SaleRecord, SaleRemover, SaleRepository,
    SaleWriteError,
};
use sea_orm::{
    ColumnTrait, DatabaseConnection, DatabaseTransaction, EntityTrait, FromQueryResult,
    PartialModelTrait, QueryFilter, QueryOrder, QuerySelect, Select,
};
use uuid::Uuid;

use super::sale_copies::{delete_extra_copies, extra_copy_ids};
use super::sale_rows::{CountRow, DailyRow, FactsRow, RecordRow};
use super::sale_summaries::{bounded_total, daily_totals, sold_between, totals_by_menu_item};
use super::sale_writes::{delete_sales, insert_sales};
use crate::db::business_scope::in_business_tx;
use crate::db::entities::{menu_item, sale};
use crate::db::map_db_err::map_db_err;

#[derive(Clone)]
pub struct SeaOrmSaleRepository {
    db: DatabaseConnection,
}

impl SeaOrmSaleRepository {
    #[must_use]
    pub const fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    async fn rows<M, T>(
        &self,
        business_id: Uuid,
        query: Select<sale::Entity>,
    ) -> Result<Vec<T>, StorageError>
    where
        M: FromQueryResult + Send + Sync,
        T: TryFrom<M, Error = StorageError>,
    {
        let query = &query;
        in_business_tx(&self.db, business_id, |tx| async move {
            query.clone().into_model::<M>().all(tx.as_ref()).await
        })
        .await
        .map_err(|error| map_db_err(&error))?
        .into_iter()
        .map(T::try_from)
        .collect()
    }
}

impl SaleRepository for SeaOrmSaleRepository {
    async fn page(
        &self,
        business_id: Uuid,
        range: SaleRange,
        offset: u64,
        limit: u64,
    ) -> Result<Vec<SaleRecord>, StorageError> {
        let query = sold_between(business_id, range)
            .inner_join(menu_item::Entity)
            .order_by_desc(sale::Column::SoldOn)
            .order_by_desc(sale::Column::CreatedAt)
            .order_by_desc(sale::Column::Id)
            .offset(offset)
            .limit(limit)
            .select_only();
        self.rows::<RecordRow, _>(business_id, RecordRow::select_cols(query))
            .await
    }

    async fn count(
        &self,
        business_id: Uuid,
        range: SaleRange,
        cap: u64,
    ) -> Result<u64, StorageError> {
        in_business_tx(&self.db, business_id, |tx| async move {
            bounded_total(tx.as_ref(), sold_between(business_id, range), cap).await
        })
        .await
        .map_err(|error| map_db_err(&error))
    }

    async fn insert(&self, sales: &[Sale]) -> Result<(), SaleWriteError> {
        insert_sales(&self.db, sales).await
    }

    async fn delete(&self, business_id: Uuid, ids: &[Uuid]) -> Result<u64, StorageError> {
        delete_sales(&self.db, business_id, ids).await
    }

    async fn redundant(&self, business_id: Uuid) -> Result<Vec<SaleRecord>, StorageError> {
        let query = sale::Entity::find()
            .inner_join(menu_item::Entity)
            .filter(sale::Column::BusinessId.eq(business_id))
            .filter(sale::Column::Id.in_subquery(extra_copy_ids(business_id)))
            .order_by_desc(sale::Column::SoldOn)
            .order_by_asc(sale::Column::CreatedAt)
            .order_by_asc(sale::Column::Id)
            .limit(REDUNDANT_ROW_LIMIT)
            .select_only();
        self.rows::<RecordRow, _>(business_id, RecordRow::select_cols(query))
            .await
    }

    async fn facts_between(
        &self,
        business_id: Uuid,
        range: SaleRange,
    ) -> Result<Vec<SaleFacts>, StorageError> {
        let query = FactsRow::select_cols(sold_between(business_id, range).select_only());
        self.rows::<FactsRow, _>(business_id, query).await
    }

    async fn daily_units(
        &self,
        business_id: Uuid,
        from: NaiveDate,
        to: NaiveDate,
    ) -> Result<Vec<DailyUnits>, StorageError> {
        self.rows::<DailyRow, _>(
            business_id,
            daily_totals(business_id, SaleRange { from, to }),
        )
        .await
    }

    async fn counts_by_menu_item(
        &self,
        business_id: Uuid,
    ) -> Result<Vec<(Uuid, u64)>, StorageError> {
        self.rows::<CountRow, _>(business_id, totals_by_menu_item(business_id))
            .await
    }
}

impl SaleRemover<DatabaseTransaction> for SeaOrmSaleRepository {
    async fn delete_extra_copies_within(
        &self,
        unit: &mut DatabaseTransaction,
        business_id: Uuid,
        ids: &[Uuid],
    ) -> Result<(), StorageError> {
        delete_extra_copies(unit, business_id, ids).await
    }
}
