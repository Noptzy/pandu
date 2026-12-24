use std::cmp::Reverse;
use std::collections::HashMap;

use chrono::NaiveDate;
use pandu_domain::calendar::business_date;
use pandu_domain::menu::MenuRepository;
use pandu_domain::ports::Clock;
use pandu_domain::production::SalesWindow;
use pandu_domain::sales::{SaleFacts, SaleRange, SaleRepository};
use uuid::Uuid;

use crate::auth::owner::AuthenticatedOwner;
use crate::sales::error::SalesError;

pub const DIGEST_ITEMS: usize = 10;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuSales {
    pub name: String,
    pub units: u64,
    pub revenue: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SalesDigest {
    pub from: NaiveDate,
    pub to: NaiveDate,
    pub rows: u64,
    pub units: u64,
    pub revenue: i64,
    pub best: Vec<MenuSales>,
    pub sold_menus: usize,
    pub duplicates: usize,
}

pub struct SalesDigestUseCase<M, S, C> {
    menu: M,
    sales: S,
    clock: C,
}

fn per_menu(facts: &[SaleFacts]) -> HashMap<Uuid, (u64, i64)> {
    let mut totals: HashMap<Uuid, (u64, i64)> = HashMap::new();
    for sale in facts {
        let entry = totals.entry(sale.menu_item_id).or_default();
        entry.0 = entry.0.saturating_add(u64::from(sale.quantity));
        entry.1 = entry.1.saturating_add(sale.revenue);
    }
    totals
}

impl<M: MenuRepository, S: SaleRepository, C: Clock> SalesDigestUseCase<M, S, C> {
    pub const fn new(menu: M, sales: S, clock: C) -> Self {
        Self { menu, sales, clock }
    }

    pub async fn execute(&self, owner: &AuthenticatedOwner) -> Result<SalesDigest, SalesError> {
        let window = SalesWindow::ending(business_date(self.clock.now()));
        let range = SaleRange {
            from: window.from,
            to: window.to,
        };
        let facts = self.sales.facts_between(owner.business_id, range).await?;
        let totals = per_menu(&facts);
        let mut best: Vec<MenuSales> = self
            .menu
            .list(owner.business_id)
            .await?
            .into_iter()
            .filter_map(|item| {
                totals.get(&item.id).map(|(units, revenue)| MenuSales {
                    name: item.fields.name,
                    units: *units,
                    revenue: *revenue,
                })
            })
            .collect();
        let sold_menus = best.len();
        best.sort_by_cached_key(|sold| (Reverse(sold.units), sold.name.to_lowercase()));
        best.truncate(DIGEST_ITEMS);
        Ok(SalesDigest {
            from: range.from,
            to: range.to,
            rows: u64::try_from(facts.len()).unwrap_or(u64::MAX),
            units: totals.values().map(|total| total.0).sum(),
            revenue: totals
                .values()
                .fold(0, |sum, total| sum.saturating_add(total.1)),
            best,
            sold_menus,
            duplicates: self.sales.redundant(owner.business_id).await?.len(),
        })
    }
}
