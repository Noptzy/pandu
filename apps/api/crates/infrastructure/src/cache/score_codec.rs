use pandu_domain::StorageError;
use pandu_domain::area::{FactorKey, FactorSet, FnbCounts, Rank, Verdict};
use pandu_domain::area::{ProfileFacts, ScoredArea};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum StoredVerdict {
    VeryPromising,
    Promising,
    NeedsFieldCheck,
    NotPromising,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredArea {
    id: i16,
    name: String,
    population: u32,
    area_km2_scaled: u64,
    cafe: u32,
    restaurant: u32,
    snack: u32,
    factors: [i64; 6],
    confidence: String,
    competitors: u32,
    competitors_certain: u32,
    potential_customers: u32,
    reasons: Vec<String>,
    risks: Vec<String>,
    score: u8,
    rank: u8,
    verdict: StoredVerdict,
    density_per_km2: u64,
    density_rank: u8,
}

impl From<Verdict> for StoredVerdict {
    fn from(verdict: Verdict) -> Self {
        match verdict {
            Verdict::VeryPromising => Self::VeryPromising,
            Verdict::Promising => Self::Promising,
            Verdict::NeedsFieldCheck => Self::NeedsFieldCheck,
            Verdict::NotPromising => Self::NotPromising,
        }
    }
}

impl From<StoredVerdict> for Verdict {
    fn from(verdict: StoredVerdict) -> Self {
        match verdict {
            StoredVerdict::VeryPromising => Self::VeryPromising,
            StoredVerdict::Promising => Self::Promising,
            StoredVerdict::NeedsFieldCheck => Self::NeedsFieldCheck,
            StoredVerdict::NotPromising => Self::NotPromising,
        }
    }
}

impl From<&ScoredArea> for StoredArea {
    fn from(area: &ScoredArea) -> Self {
        Self {
            id: area.id,
            name: area.name.clone(),
            population: area.population,
            area_km2_scaled: area.area_km2_scaled,
            cafe: area.counts.cafe,
            restaurant: area.counts.restaurant,
            snack: area.counts.snack,
            factors: FactorKey::ALL.map(|key| i64::from(area.facts.factors.get(key))),
            confidence: area.facts.confidence.clone(),
            competitors: area.facts.competitors,
            competitors_certain: area.facts.competitors_certain,
            potential_customers: area.facts.potential_customers,
            reasons: area.facts.reasons.clone(),
            risks: area.facts.risks.clone(),
            score: area.score,
            rank: area.rank.get(),
            verdict: area.verdict.into(),
            density_per_km2: area.density_per_km2,
            density_rank: area.density_rank.get(),
        }
    }
}

fn corrupt(reason: impl std::fmt::Display) -> StorageError {
    StorageError::Corrupt(reason.to_string())
}

impl TryFrom<StoredArea> for ScoredArea {
    type Error = StorageError;

    fn try_from(stored: StoredArea) -> Result<Self, Self::Error> {
        Ok(Self {
            id: stored.id,
            name: stored.name,
            population: stored.population,
            area_km2_scaled: stored.area_km2_scaled,
            counts: FnbCounts {
                cafe: stored.cafe,
                restaurant: stored.restaurant,
                snack: stored.snack,
            },
            facts: ProfileFacts {
                factors: FactorSet::from_scaled(stored.factors).map_err(corrupt)?,
                confidence: stored.confidence,
                competitors: stored.competitors,
                competitors_certain: stored.competitors_certain,
                potential_customers: stored.potential_customers,
                reasons: stored.reasons,
                risks: stored.risks,
            },
            score: stored.score,
            rank: Rank::new(usize::from(stored.rank)).map_err(corrupt)?,
            verdict: stored.verdict.into(),
            density_per_km2: stored.density_per_km2,
            density_rank: Rank::new(usize::from(stored.density_rank)).map_err(corrupt)?,
        })
    }
}

pub fn encode(areas: &[ScoredArea]) -> Result<String, StorageError> {
    let stored: Vec<StoredArea> = areas.iter().map(StoredArea::from).collect();
    serde_json::to_string(&stored).map_err(corrupt)
}

pub fn decode(payload: &str) -> Result<Vec<ScoredArea>, StorageError> {
    let stored: Vec<StoredArea> = serde_json::from_str(payload).map_err(corrupt)?;
    stored.into_iter().map(ScoredArea::try_from).collect()
}
