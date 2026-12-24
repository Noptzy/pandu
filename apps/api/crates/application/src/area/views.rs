use pandu_domain::area::factors::FACTOR_COUNT;
use pandu_domain::area::score::POINT;
use pandu_domain::area::{
    Comparison, FactorKey, FactorReading, FactorSet, FnbCounts, Profile, ProfileWeights, Rank,
    ScoredArea, Verdict,
};

const HUNDREDTH_OF_A_POINT: u32 = POINT / 100;
const HALF_HUNDREDTH: u32 = HUNDREDTH_OF_A_POINT / 2;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AreaSummary {
    pub id: i16,
    pub name: String,
    pub score: u8,
    pub rank: Rank,
    pub verdict: Verdict,
    pub density_per_km2: u64,
    pub density_rank: Rank,
    pub area_km2_scaled: u64,
    pub counts: FnbCounts,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FactorBreakdown {
    pub key: FactorKey,
    pub value: u8,
    pub weight: u32,
    pub contribution_hundredths: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AreaDetail {
    pub summary: AreaSummary,
    pub population: u32,
    pub factors: [FactorBreakdown; FACTOR_COUNT],
    pub confidence: String,
    pub competitors: u32,
    pub competitors_certain: u32,
    pub potential_customers: u32,
    pub reasons: Vec<String>,
    pub risks: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AreaComparison {
    pub profile: Profile,
    pub areas: Vec<AreaDetail>,
    pub comparison: Comparison,
}

impl FactorBreakdown {
    fn of(factors: &FactorSet, weights: &ProfileWeights, key: FactorKey) -> Self {
        let weight = weights.get(key);
        Self {
            key,
            value: FactorReading::of(factors, key).value,
            weight,
            contribution_hundredths: (factors.get(key) * weight + HALF_HUNDREDTH)
                / HUNDREDTH_OF_A_POINT,
        }
    }
}

impl From<&ScoredArea> for AreaSummary {
    fn from(area: &ScoredArea) -> Self {
        Self {
            id: area.id,
            name: area.name.clone(),
            score: area.score,
            rank: area.rank,
            verdict: area.verdict,
            density_per_km2: area.density_per_km2,
            density_rank: area.density_rank,
            area_km2_scaled: area.area_km2_scaled,
            counts: area.counts,
        }
    }
}

impl AreaDetail {
    #[must_use]
    pub fn new(area: &ScoredArea, weights: &ProfileWeights) -> Self {
        Self {
            summary: AreaSummary::from(area),
            population: area.population,
            factors: FactorKey::ALL
                .map(|key| FactorBreakdown::of(&area.facts.factors, weights, key)),
            confidence: area.facts.confidence.clone(),
            competitors: area.facts.competitors,
            competitors_certain: area.facts.competitors_certain,
            potential_customers: area.facts.potential_customers,
            reasons: area.facts.reasons.clone(),
            risks: area.facts.risks.clone(),
        }
    }
}
