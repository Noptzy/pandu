use std::future::ready;

use chrono::NaiveDate;
use pandu_domain::StorageError;
use pandu_domain::production::DailyUnits;
use pandu_domain::sales::{
    REDUNDANT_ROW_LIMIT, Sale, SaleFacts, SaleRange, SaleRecord, SaleRemover, SaleRepository,
    SaleWriteError,
};
use uuid::Uuid;

use crate::fake_kitchen_store::FakeKitchenStore;
use crate::fake_unit::FakeUnit;

impl FakeKitchenStore {
    fn add_sales(&self, added: &[Sale]) -> Result<(), SaleWriteError> {
        self.reach()?;
        if let Some(error) = self.take_insert_failure() {
            return Err(error.into());
        }
        let menu = self.menu_items();
        let known = added.iter().all(|sale| {
            menu.iter().any(|item| {
                item.id == sale.facts.menu_item_id && item.business_id == sale.business_id
            })
        });
        if !known {
            return Err(SaleWriteError::UnknownMenuItem);
        }
        self.change_sales(|sales| sales.extend_from_slice(added));
        Ok(())
    }

    fn remove_sales(&self, business_id: Uuid, ids: &[Uuid]) -> Result<u64, StorageError> {
        self.reach()?;
        Ok(self.discard(business_id, ids))
    }

    fn discard(&self, business_id: Uuid, ids: &[Uuid]) -> u64 {
        let removed = self.change_sales(|sales| {
            let before = sales.len();
            sales.retain(|sale| sale.business_id != business_id || !ids.contains(&sale.id));
            before - sales.len()
        });
        u64::try_from(removed).unwrap_or(u64::MAX)
    }

    fn stage_removal(
        &self,
        unit: &mut FakeUnit,
        business_id: Uuid,
        ids: &[Uuid],
    ) -> Result<(), StorageError> {
        self.reach()?;
        if let Some(error) = self.take_delete_failure() {
            return Err(error);
        }
        let mut extra: Vec<Uuid> = self
            .extra_copies(business_id)?
            .into_iter()
            .map(|copy| copy.sale.id)
            .collect();
        extra.retain(|id| ids.contains(id));
        let store = self.clone();
        unit.on_commit(move || {
            store.discard(business_id, &extra);
        });
        Ok(())
    }
}

impl SaleRemover<FakeUnit> for FakeKitchenStore {
    fn delete_extra_copies_within(
        &self,
        unit: &mut FakeUnit,
        business_id: Uuid,
        ids: &[Uuid],
    ) -> impl Future<Output = Result<(), StorageError>> + Send {
        ready(self.stage_removal(unit, business_id, ids))
    }
}

impl SaleRepository for FakeKitchenStore {
    fn page(
        &self,
        business_id: Uuid,
        range: SaleRange,
        offset: u64,
        limit: u64,
    ) -> impl Future<Output = Result<Vec<SaleRecord>, StorageError>> + Send {
        ready(self.within(business_id, range).map(|found| {
            let skipped = usize::try_from(offset).unwrap_or(usize::MAX);
            let taken = usize::try_from(limit).unwrap_or(usize::MAX);
            self.named(found.into_iter().skip(skipped).take(taken).collect())
        }))
    }

    fn count(
        &self,
        business_id: Uuid,
        range: SaleRange,
        cap: u64,
    ) -> impl Future<Output = Result<u64, StorageError>> + Send {
        ready(
            self.within(business_id, range)
                .map(|found| u64::try_from(found.len()).unwrap_or(u64::MAX).min(cap)),
        )
    }

    fn insert(&self, sales: &[Sale]) -> impl Future<Output = Result<(), SaleWriteError>> + Send {
        ready(self.add_sales(sales))
    }

    fn delete(
        &self,
        business_id: Uuid,
        ids: &[Uuid],
    ) -> impl Future<Output = Result<u64, StorageError>> + Send {
        ready(self.remove_sales(business_id, ids))
    }

    fn redundant(
        &self,
        business_id: Uuid,
    ) -> impl Future<Output = Result<Vec<SaleRecord>, StorageError>> + Send {
        ready(self.extra_copies(business_id).map(|mut copies| {
            copies.truncate(usize::try_from(REDUNDANT_ROW_LIMIT).unwrap_or(usize::MAX));
            copies
        }))
    }

    fn facts_between(
        &self,
        business_id: Uuid,
        range: SaleRange,
    ) -> impl Future<Output = Result<Vec<SaleFacts>, StorageError>> + Send {
        ready(
            self.within(business_id, range)
                .map(|found| found.into_iter().map(|sale| sale.facts).collect()),
        )
    }

    fn daily_units(
        &self,
        business_id: Uuid,
        from: NaiveDate,
        to: NaiveDate,
    ) -> impl Future<Output = Result<Vec<DailyUnits>, StorageError>> + Send {
        ready(self.units_per_day(business_id, SaleRange { from, to }))
    }

    fn counts_by_menu_item(
        &self,
        business_id: Uuid,
    ) -> impl Future<Output = Result<Vec<(Uuid, u64)>, StorageError>> + Send {
        ready(self.rows_per_item(business_id))
    }
}
