use super::criteria::{CRITERIA_COUNT, Criterion};
use super::saw::{RawMetrics, SawError};
use super::window::{SalesSummary, per_day};
use crate::menu::MenuItem;

pub const GROWTH_CAP: f64 = 2.0;
const FLAT_GROWTH: f64 = 1.0;

fn growth(summary: &SalesSummary, item: &MenuItem) -> f64 {
    let sales = summary.item(item.id);
    if summary.earlier_days == 0 {
        return FLAT_GROWTH;
    }
    let recent = per_day(sales.recent, summary.recent_days);
    let earlier = per_day(sales.earlier, summary.earlier_days);
    if earlier > 0.0 {
        (recent / earlier).min(GROWTH_CAP)
    } else if recent > 0.0 {
        GROWTH_CAP
    } else {
        0.0
    }
}

fn rupiah(amount: i64) -> f64 {
    u32::try_from(amount.max(0)).map_or(f64::from(u32::MAX), f64::from)
}

pub fn raw_metrics(item: &MenuItem, summary: &SalesSummary) -> Result<RawMetrics, SawError> {
    let daily = summary.daily_rate(item.id);
    let stock = f64::from(item.fields.stock);
    let shelf_life = f64::from(item.fields.shelf_life_days);
    let mut values = [0.0; CRITERIA_COUNT];
    values[Criterion::AverageSales.index()] = daily;
    values[Criterion::Margin.index()] = rupiah(item.fields.margin());
    values[Criterion::Growth.index()] = growth(summary, item);
    values[Criterion::ProductionCost.index()] = rupiah(item.fields.cost);
    if daily > 0.0 {
        values[Criterion::StockTurnover.index()] = daily / (daily + stock);
        values[Criterion::SpoilageRisk.index()] = (daily + stock) / (daily * shelf_life);
    }
    RawMetrics::new(values)
}
