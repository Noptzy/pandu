use std::cmp::Ordering;

use thiserror::Error;

use super::criteria::{CRITERIA_COUNT, Criterion, CriterionKind};
use super::weights::{WEIGHT_TOTAL, Weights};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum SawError {
    #[error("nilai {} harus berupa angka biasa", .0.code())]
    NotFinite(Criterion),
    #[error("nilai {} tidak boleh negatif", .0.code())]
    Negative(Criterion),
    #[error("nilai ternormalisasi {} harus antara 0 dan 1", .0.code())]
    RatingOutOfRange(Criterion),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RawMetrics([f64; CRITERIA_COUNT]);

impl RawMetrics {
    pub fn new(values: [f64; CRITERIA_COUNT]) -> Result<Self, SawError> {
        for criterion in Criterion::ALL {
            let value = values[criterion.index()];
            if !value.is_finite() {
                return Err(SawError::NotFinite(criterion));
            }
            if value < 0.0 {
                return Err(SawError::Negative(criterion));
            }
        }
        Ok(Self(values))
    }

    #[must_use]
    pub const fn get(&self, criterion: Criterion) -> f64 {
        self.0[criterion.index()]
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ratings([f64; CRITERIA_COUNT]);

impl Ratings {
    pub fn new(values: [f64; CRITERIA_COUNT]) -> Result<Self, SawError> {
        for criterion in Criterion::ALL {
            if !(0.0..=1.0).contains(&values[criterion.index()]) {
                return Err(SawError::RatingOutOfRange(criterion));
            }
        }
        Ok(Self(values))
    }

    #[must_use]
    pub const fn get(&self, criterion: Criterion) -> f64 {
        self.0[criterion.index()]
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ranked {
    pub index: usize,
    pub rank: usize,
    pub score: f64,
    pub contributions: [f64; CRITERIA_COUNT],
}

fn best_value(items: &[RawMetrics], criterion: Criterion) -> f64 {
    let values = items.iter().map(|item| item.get(criterion));
    match criterion.kind() {
        CriterionKind::Benefit => values.fold(0.0, f64::max),
        CriterionKind::Cost => values.fold(f64::INFINITY, f64::min),
    }
}

fn rate(kind: CriterionKind, value: f64, best: f64) -> f64 {
    match kind {
        CriterionKind::Benefit if best > 0.0 => value / best,
        CriterionKind::Benefit => 0.0,
        CriterionKind::Cost if value > best => best / value,
        CriterionKind::Cost => 1.0,
    }
}

#[must_use]
pub fn normalise(items: &[RawMetrics]) -> Vec<Ratings> {
    let mut rows = vec![[0.0; CRITERIA_COUNT]; items.len()];
    for criterion in Criterion::ALL {
        let best = best_value(items, criterion);
        for (row, item) in rows.iter_mut().zip(items) {
            row[criterion.index()] = rate(criterion.kind(), item.get(criterion), best);
        }
    }
    rows.into_iter().map(Ratings).collect()
}

#[must_use]
pub fn rank(weights: &Weights, ratings: &[Ratings]) -> Vec<Ranked> {
    let mut ranked: Vec<Ranked> = ratings
        .iter()
        .enumerate()
        .map(|(index, rating)| {
            let contributions = Criterion::ALL.map(|criterion| {
                rating.get(criterion) * f64::from(weights.get(criterion)) / f64::from(WEIGHT_TOTAL)
            });
            Ranked {
                index,
                rank: 0,
                score: contributions.iter().sum(),
                contributions,
            }
        })
        .collect();
    ranked.sort_by(|left, right| {
        right
            .score
            .partial_cmp(&left.score)
            .unwrap_or(Ordering::Equal)
    });
    for (position, item) in ranked.iter_mut().enumerate() {
        item.rank = position + 1;
    }
    ranked
}
