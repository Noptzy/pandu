use crate::area::{FactorSet, FnbCounts};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileFacts {
    pub factors: FactorSet,
    pub confidence: String,
    pub competitors: u32,
    pub competitors_certain: u32,
    pub potential_customers: u32,
    pub reasons: Vec<String>,
    pub risks: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AreaRecord {
    pub id: i16,
    pub name: String,
    pub population: u32,
    pub area_km2_scaled: u64,
    pub counts: FnbCounts,
    pub facts: ProfileFacts,
}
