use std::cmp::Reverse;

use thiserror::Error;

use super::compare_text::summary_sentence;
use super::factors::{FACTOR_COUNT, FACTOR_SCALE, FactorKey, FactorSet};
use super::score::AreaScore;

pub const MIN_COMPARED: usize = 2;
pub const MAX_COMPARED: usize = 3;
pub const SHOWN_MAX: u8 = 100;

const HALF_SCALE: u32 = FACTOR_SCALE / 2;

const TIE_ORDER: [FactorKey; FACTOR_COUNT] = [
    FactorKey::Demand,
    FactorKey::Fit,
    FactorKey::Competition,
    FactorKey::Access,
    FactorKey::Attractors,
    FactorKey::Purchasing,
];

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum CompareError {
    #[error("perbandingan butuh 2 sampai 3 area, bukan {0}")]
    AreaCount(usize),
    #[error("nama area tidak boleh kosong")]
    BlankName,
    #[error("area {0} dipilih lebih dari sekali")]
    Duplicate(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompareEntry {
    name: String,
    factors: FactorSet,
    score: AreaScore,
}

impl CompareEntry {
    pub fn new(name: &str, factors: FactorSet, score: AreaScore) -> Result<Self, CompareError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(CompareError::BlankName);
        }
        Ok(Self {
            name: name.to_owned(),
            factors,
            score,
        })
    }

    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FactorReading {
    pub key: FactorKey,
    pub value: u8,
}

impl FactorReading {
    #[must_use]
    pub fn of(factors: &FactorSet, key: FactorKey) -> Self {
        let scaled = factors.get(key);
        let value = u8::try_from((scaled + HALF_SCALE) / FACTOR_SCALE)
            .map_or(SHOWN_MAX, |shown| shown.min(SHOWN_MAX));
        Self { key, value }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Comparison {
    pub winner_index: usize,
    pub winner_name: String,
    pub winner_score: u8,
    pub strongest: FactorReading,
    pub weakest: FactorReading,
    pub summary: String,
}

fn reject_duplicates(entries: &[CompareEntry]) -> Result<(), CompareError> {
    for (position, entry) in entries.iter().enumerate() {
        if entries[..position]
            .iter()
            .any(|earlier| earlier.name == entry.name)
        {
            return Err(CompareError::Duplicate(entry.name.clone()));
        }
    }
    Ok(())
}

pub fn compare_areas(entries: &[CompareEntry]) -> Result<Comparison, CompareError> {
    if !(MIN_COMPARED..=MAX_COMPARED).contains(&entries.len()) {
        return Err(CompareError::AreaCount(entries.len()));
    }
    reject_duplicates(entries)?;
    let (winner_index, winner) = entries
        .iter()
        .enumerate()
        .max_by_key(|(index, entry)| (entry.score.rounded(), Reverse(*index)))
        .ok_or(CompareError::AreaCount(0))?;
    let readings = TIE_ORDER.map(|key| FactorReading::of(&winner.factors, key));
    let strongest = readings
        .into_iter()
        .skip(1)
        .fold(readings[0], |best, reading| {
            if reading.value > best.value {
                reading
            } else {
                best
            }
        });
    let weakest = readings
        .into_iter()
        .skip(1)
        .fold(readings[0], |worst, reading| {
            if reading.value < worst.value {
                reading
            } else {
                worst
            }
        });
    let winner_score = winner.score.rounded();
    Ok(Comparison {
        winner_index,
        winner_name: winner.name.clone(),
        winner_score,
        strongest,
        weakest,
        summary: summary_sentence(&winner.name, winner_score, strongest, weakest),
    })
}
