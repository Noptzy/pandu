use thiserror::Error;

pub const FACTOR_COUNT: usize = 6;
pub const FACTOR_SCALE: u32 = 10_000;
pub const FACTOR_MAX_SCALED: u32 = 100 * FACTOR_SCALE;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FactorKey {
    Demand,
    Fit,
    Purchasing,
    Competition,
    Access,
    Attractors,
}

impl FactorKey {
    pub const ALL: [Self; FACTOR_COUNT] = [
        Self::Demand,
        Self::Fit,
        Self::Purchasing,
        Self::Competition,
        Self::Access,
        Self::Attractors,
    ];

    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Demand => "D",
            Self::Fit => "F",
            Self::Purchasing => "P",
            Self::Competition => "K",
            Self::Access => "A",
            Self::Attractors => "G",
        }
    }

    #[must_use]
    pub const fn index(self) -> usize {
        self as usize
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum FactorError {
    #[error("faktor {} di luar rentang 0 sampai 100", .key.code())]
    OutOfRange { key: FactorKey, value: i64 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FactorSet([u32; FACTOR_COUNT]);

impl FactorSet {
    pub fn from_scaled(values: [i64; FACTOR_COUNT]) -> Result<Self, FactorError> {
        let mut checked = [0; FACTOR_COUNT];
        for (key, value) in FactorKey::ALL.into_iter().zip(values) {
            checked[key.index()] = u32::try_from(value)
                .ok()
                .filter(|candidate| *candidate <= FACTOR_MAX_SCALED)
                .ok_or(FactorError::OutOfRange { key, value })?;
        }
        Ok(Self(checked))
    }

    #[must_use]
    pub const fn get(&self, key: FactorKey) -> u32 {
        self.0[key.index()]
    }
}
