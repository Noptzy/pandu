use std::cmp::Reverse;

use pandu_domain::area::factors::FACTOR_COUNT;
use pandu_domain::area::weights::WEIGHT_TOTAL;
use pandu_domain::area::{FactorKey, ProfileWeights};
use serde_json::Value;

use super::tool_error::ToolError;

const UNITS: f64 = 10_000.0;
const LARGEST_WEIGHT: f64 = 1_000_000.0;

pub const WEIGHT_NAMES: [(&str, FactorKey); FACTOR_COUNT] = [
    ("permintaan", FactorKey::Demand),
    ("kecocokan_pelanggan", FactorKey::Fit),
    ("daya_beli", FactorKey::Purchasing),
    ("persaingan", FactorKey::Competition),
    ("akses", FactorKey::Access),
    ("penarik_keramaian", FactorKey::Attractors),
];

fn unreadable() -> ToolError {
    ToolError::invalid("Bobot harus angka nol atau lebih, dan tidak boleh semuanya nol.")
}

fn units(value: Option<&Value>) -> Result<u64, ToolError> {
    let Some(value) = value else { return Ok(0) };
    let number = value
        .as_f64()
        .filter(|number| (0.0..=LARGEST_WEIGHT).contains(number))
        .ok_or_else(unreadable)?;
    format!("{:.0}", number.abs() * UNITS)
        .parse()
        .map_err(|_| unreadable())
}

pub fn normalise(weights: &Value) -> Result<ProfileWeights, ToolError> {
    let given = weights.as_object().ok_or_else(unreadable)?;
    let mut parts = [0_u64; FACTOR_COUNT];
    for (name, key) in WEIGHT_NAMES {
        parts[key.index()] = units(given.get(name))?;
    }
    let total: u64 = parts.iter().sum();
    if total == 0 {
        return Err(unreadable());
    }
    let whole = u64::from(WEIGHT_TOTAL);
    let mut shares = parts.map(|part| part * whole / total);
    let leftover = whole - shares.iter().sum::<u64>();
    let mut order: [usize; FACTOR_COUNT] = [0, 1, 2, 3, 4, 5];
    order.sort_by_key(|index| Reverse(parts[*index] * whole % total));
    for index in order
        .into_iter()
        .take(usize::try_from(leftover).unwrap_or_default())
    {
        shares[index] += 1;
    }
    let mut values = [0_i64; FACTOR_COUNT];
    for (value, share) in values.iter_mut().zip(shares) {
        *value = i64::try_from(share).map_err(|_| unreadable())?;
    }
    ProfileWeights::new(values).map_err(|_| unreadable())
}
