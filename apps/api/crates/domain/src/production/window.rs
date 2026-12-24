use std::collections::{BTreeSet, HashMap};

use chrono::{Days, NaiveDate};
use uuid::Uuid;

pub const PERIOD_DAYS: u32 = 30;
pub const RECENT_DAYS: u32 = 15;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DailyUnits {
    pub menu_item_id: Uuid,
    pub date: NaiveDate,
    pub units: u64,
    pub rows: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SalesWindow {
    pub from: NaiveDate,
    pub recent_from: NaiveDate,
    pub to: NaiveDate,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ItemSales {
    pub total: u64,
    pub recent: u64,
    pub earlier: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SalesSummary {
    pub sale_days: u32,
    pub recent_days: u32,
    pub earlier_days: u32,
    pub rows: u64,
    items: HashMap<Uuid, ItemSales>,
}

fn days_before(date: NaiveDate, days: u32) -> NaiveDate {
    date.checked_sub_days(Days::new(u64::from(days)))
        .unwrap_or(NaiveDate::MIN)
}

impl SalesWindow {
    #[must_use]
    pub fn ending(today: NaiveDate) -> Self {
        Self {
            from: days_before(today, PERIOD_DAYS - 1),
            recent_from: days_before(today, RECENT_DAYS - 1),
            to: today,
        }
    }

    #[must_use]
    pub fn summarise(&self, sales: &[DailyUnits]) -> SalesSummary {
        let mut summary = SalesSummary::default();
        let mut recent = BTreeSet::new();
        let mut earlier = BTreeSet::new();
        for sale in sales {
            if sale.date < self.from || sale.date > self.to {
                continue;
            }
            summary.rows += sale.rows;
            let item = summary.items.entry(sale.menu_item_id).or_default();
            item.total += sale.units;
            if sale.date >= self.recent_from {
                item.recent += sale.units;
                recent.insert(sale.date);
            } else {
                item.earlier += sale.units;
                earlier.insert(sale.date);
            }
        }
        summary.recent_days = u32::try_from(recent.len()).unwrap_or(PERIOD_DAYS);
        summary.earlier_days = u32::try_from(earlier.len()).unwrap_or(PERIOD_DAYS);
        summary.sale_days = summary.recent_days + summary.earlier_days;
        summary
    }
}

impl SalesSummary {
    #[must_use]
    pub fn item(&self, menu_item_id: Uuid) -> ItemSales {
        self.items.get(&menu_item_id).copied().unwrap_or_default()
    }

    #[must_use]
    pub fn daily_rate(&self, menu_item_id: Uuid) -> f64 {
        per_day(self.item(menu_item_id).total, self.sale_days)
    }
}

#[must_use]
pub fn per_day(units: u64, days: u32) -> f64 {
    let units = u32::try_from(units).unwrap_or(u32::MAX);
    if days == 0 {
        0.0
    } else {
        f64::from(units) / f64::from(days)
    }
}
