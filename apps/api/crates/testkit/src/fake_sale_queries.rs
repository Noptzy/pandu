use std::cmp::Reverse;
use std::collections::{BTreeMap, HashMap, HashSet};

use pandu_domain::StorageError;
use pandu_domain::production::DailyUnits;
use pandu_domain::sales::{Sale, SaleRange, SaleRecord};
use uuid::Uuid;

use crate::fake_kitchen_store::FakeKitchenStore;

impl FakeKitchenStore {
    pub(crate) fn owned_sales(&self, business_id: Uuid) -> Result<Vec<Sale>, StorageError> {
        self.reach_sales()?;
        let mut found = self.stored_sales();
        found.retain(|sale| sale.business_id == business_id);
        found.sort_by_key(|sale| Reverse((sale.facts.date, sale.created_at, sale.id)));
        Ok(found)
    }

    pub(crate) fn within(
        &self,
        business_id: Uuid,
        range: SaleRange,
    ) -> Result<Vec<Sale>, StorageError> {
        let mut found = self.owned_sales(business_id)?;
        found.retain(|sale| (range.from..=range.to).contains(&sale.facts.date));
        Ok(found)
    }

    pub(crate) fn named(&self, sales: Vec<Sale>) -> Vec<SaleRecord> {
        let names: HashMap<Uuid, String> = self
            .menu_items()
            .into_iter()
            .map(|item| (item.id, item.fields.name))
            .collect();
        sales
            .into_iter()
            .map(|sale| SaleRecord {
                product_name: names
                    .get(&sale.facts.menu_item_id)
                    .cloned()
                    .unwrap_or_default(),
                sale,
            })
            .collect()
    }

    pub(crate) fn extra_copies(&self, business_id: Uuid) -> Result<Vec<SaleRecord>, StorageError> {
        let mut oldest_first = self.owned_sales(business_id)?;
        oldest_first.sort_by_key(|sale| (sale.created_at, sale.id));
        let mut seen = HashSet::new();
        let mut copies: Vec<Sale> = oldest_first
            .into_iter()
            .filter(|sale| !seen.insert(sale.facts))
            .collect();
        copies.sort_by_key(|sale| (Reverse(sale.facts.date), sale.created_at, sale.id));
        Ok(self.named(copies))
    }

    pub(crate) fn units_per_day(
        &self,
        business_id: Uuid,
        range: SaleRange,
    ) -> Result<Vec<DailyUnits>, StorageError> {
        let mut grouped = BTreeMap::new();
        for sale in self.within(business_id, range)? {
            let found = grouped
                .entry((sale.facts.menu_item_id, sale.facts.date))
                .or_insert((0, 0));
            found.0 += u64::from(sale.facts.quantity);
            found.1 += 1;
        }
        Ok(grouped
            .into_iter()
            .map(|((menu_item_id, date), (units, rows))| DailyUnits {
                menu_item_id,
                date,
                units,
                rows,
            })
            .collect())
    }

    pub(crate) fn rows_per_item(
        &self,
        business_id: Uuid,
    ) -> Result<Vec<(Uuid, u64)>, StorageError> {
        let mut counts = BTreeMap::new();
        for sale in self.owned_sales(business_id)? {
            *counts.entry(sale.facts.menu_item_id).or_insert(0) += 1;
        }
        Ok(counts.into_iter().collect())
    }
}
