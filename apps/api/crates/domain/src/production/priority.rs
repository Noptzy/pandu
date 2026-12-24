use thiserror::Error;
use uuid::Uuid;

use super::criteria::CRITERIA_COUNT;
use super::metrics::raw_metrics;
use super::note::ProductionNote;
use super::quantity::{MAX_INPUT, ProductionInput, QuantityError};
use super::saw::{Ranked, RawMetrics, SawError, normalise, rank};
use super::weights::Weights;
use super::window::SalesSummary;
use crate::menu::{MenuItem, Unit};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum PriorityError {
    #[error(transparent)]
    Scoring(#[from] SawError),
    #[error(transparent)]
    Quantity(#[from] QuantityError),
}

#[derive(Debug, Clone, PartialEq)]
pub struct PriorityLine {
    pub rank: usize,
    pub menu_item_id: Uuid,
    pub name: String,
    pub unit: Unit,
    pub score: f64,
    pub contributions: [f64; CRITERIA_COUNT],
    pub stock: u32,
    pub daily_sales: f64,
    pub quantity: u32,
    pub note: Option<ProductionNote>,
}

fn line(
    item: &MenuItem,
    summary: &SalesSummary,
    rank: usize,
    ranked: Option<&Ranked>,
) -> Result<PriorityLine, PriorityError> {
    let sold = i64::try_from(summary.item(item.id).total)
        .unwrap_or(MAX_INPUT)
        .min(MAX_INPUT);
    let decision = ProductionInput::new(
        sold,
        i64::from(summary.sale_days.max(1)),
        i64::from(item.fields.stock),
        i64::from(item.fields.shelf_life_days),
    )?
    .decide();
    Ok(PriorityLine {
        rank,
        menu_item_id: item.id,
        name: item.fields.name.clone(),
        unit: item.fields.unit,
        score: ranked.map_or(0.0, |found| found.score),
        contributions: ranked.map_or([0.0; CRITERIA_COUNT], |found| found.contributions),
        stock: item.fields.stock,
        daily_sales: summary.daily_rate(item.id),
        quantity: decision.quantity,
        note: decision.note,
    })
}

pub fn prioritise(
    items: &[MenuItem],
    summary: &SalesSummary,
    weights: &Weights,
) -> Result<Vec<PriorityLine>, PriorityError> {
    let mut ordered: Vec<&MenuItem> = items.iter().collect();
    ordered.sort_by_cached_key(|item| (item.fields.name.to_lowercase(), item.id));
    let (sold, unsold): (Vec<_>, Vec<_>) = ordered
        .into_iter()
        .partition(|item| summary.item(item.id).total > 0);
    let metrics = sold
        .iter()
        .map(|item| raw_metrics(item, summary))
        .collect::<Result<Vec<RawMetrics>, _>>()?;
    let mut lines = Vec::with_capacity(items.len());
    for found in rank(weights, &normalise(&metrics)) {
        lines.push(line(sold[found.index], summary, found.rank, Some(&found))?);
    }
    for item in unsold {
        lines.push(line(item, summary, lines.len() + 1, None)?);
    }
    Ok(lines)
}
