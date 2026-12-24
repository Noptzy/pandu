use thiserror::Error;

use super::criteria::{CRITERIA_COUNT, Criterion};

pub const WEIGHT_TOTAL: u32 = 100;

const fn total(values: &[u32; CRITERIA_COUNT]) -> u32 {
    let mut sum = 0;
    let mut index = 0;
    while index < CRITERIA_COUNT {
        sum += values[index];
        index += 1;
    }
    sum
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum WeightError {
    #[error("bobot {} bernilai {}, harus antara 0 dan 100", .criterion.code(), .value)]
    OutOfRange { criterion: Criterion, value: i64 },
    #[error("total bobot {total}, harus tepat 100")]
    TotalNotOneHundred { total: i64 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Weights([u32; CRITERIA_COUNT]);

impl Weights {
    pub fn new(values: [i64; CRITERIA_COUNT]) -> Result<Self, WeightError> {
        let mut checked = [0; CRITERIA_COUNT];
        for (criterion, value) in Criterion::ALL.into_iter().zip(values) {
            checked[criterion.index()] = u32::try_from(value)
                .ok()
                .filter(|candidate| *candidate <= WEIGHT_TOTAL)
                .ok_or(WeightError::OutOfRange { criterion, value })?;
        }
        match total(&checked) {
            WEIGHT_TOTAL => Ok(Self(checked)),
            other => Err(WeightError::TotalNotOneHundred {
                total: i64::from(other),
            }),
        }
    }

    pub(super) const fn preset(values: [u32; CRITERIA_COUNT]) -> Self {
        assert!(total(&values) == WEIGHT_TOTAL);
        Self(values)
    }

    #[must_use]
    pub const fn get(&self, criterion: Criterion) -> u32 {
        self.0[criterion.index()]
    }

    #[must_use]
    pub const fn percentages(&self) -> [u32; CRITERIA_COUNT] {
        self.0
    }
}
