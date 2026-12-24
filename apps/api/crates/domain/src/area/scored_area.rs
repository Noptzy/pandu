use crate::area::{FnbCounts, ProfileFacts, Rank, Verdict};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScoredArea {
    pub id: i16,
    pub name: String,
    pub population: u32,
    pub area_km2_scaled: u64,
    pub counts: FnbCounts,
    pub facts: ProfileFacts,
    pub score: u8,
    pub rank: Rank,
    pub verdict: Verdict,
    pub density_per_km2: u64,
    pub density_rank: Rank,
}
