use thiserror::Error;

use super::factors::{FACTOR_COUNT, FactorKey};
use super::profile::Profile;

pub const WEIGHT_TOTAL: u32 = 100;

const COFFEE_DEFAULT: [u32; FACTOR_COUNT] = [20, 20, 10, 20, 15, 15];
const EATERY_DEFAULT: [u32; FACTOR_COUNT] = [20, 20, 10, 20, 15, 15];

const fn total(values: &[u32; FACTOR_COUNT]) -> u32 {
    let mut sum = 0;
    let mut index = 0;
    while index < FACTOR_COUNT {
        sum += values[index];
        index += 1;
    }
    sum
}

const _: () = assert!(total(&COFFEE_DEFAULT) == WEIGHT_TOTAL);
const _: () = assert!(total(&EATERY_DEFAULT) == WEIGHT_TOTAL);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum WeightError {
    #[error("bobot {} bernilai {}, harus antara 0 dan 100", .key.code(), .value)]
    OutOfRange { key: FactorKey, value: i64 },
    #[error("total bobot {total}, harus tepat 100")]
    TotalNotOneHundred { total: i64 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProfileWeights([u32; FACTOR_COUNT]);

impl ProfileWeights {
    pub fn new(values: [i64; FACTOR_COUNT]) -> Result<Self, WeightError> {
        let mut checked = [0; FACTOR_COUNT];
        for (key, value) in FactorKey::ALL.into_iter().zip(values) {
            checked[key.index()] = u32::try_from(value)
                .ok()
                .filter(|candidate| *candidate <= WEIGHT_TOTAL)
                .ok_or(WeightError::OutOfRange { key, value })?;
        }
        match total(&checked) {
            WEIGHT_TOTAL => Ok(Self(checked)),
            other => Err(WeightError::TotalNotOneHundred {
                total: i64::from(other),
            }),
        }
    }

    #[must_use]
    pub const fn default_for(profile: Profile) -> Self {
        match profile {
            Profile::Coffee => Self(COFFEE_DEFAULT),
            Profile::Eatery => Self(EATERY_DEFAULT),
        }
    }

    #[must_use]
    pub const fn get(&self, key: FactorKey) -> u32 {
        self.0[key.index()]
    }
}
