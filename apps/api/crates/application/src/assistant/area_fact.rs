use std::cmp::Reverse;

use pandu_domain::area::factors::FACTOR_COUNT;
use pandu_domain::area::{FactorKey, FactorReading, Profile, ScoredArea, Verdict};
use serde_json::{Map, Value, json};

use crate::area::AreaDetail;

const DISPLAY_ORDER: [FactorKey; FACTOR_COUNT] = [
    FactorKey::Demand,
    FactorKey::Fit,
    FactorKey::Competition,
    FactorKey::Access,
    FactorKey::Attractors,
    FactorKey::Purchasing,
];

#[must_use]
pub const fn factor_label(key: FactorKey) -> &'static str {
    match key {
        FactorKey::Demand => "permintaan",
        FactorKey::Fit => "kecocokan pelanggan",
        FactorKey::Purchasing => "daya beli",
        FactorKey::Competition => "persaingan",
        FactorKey::Access => "akses",
        FactorKey::Attractors => "penarik keramaian",
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AreaFact {
    pub id: i16,
    pub name: String,
    pub score: u8,
    pub rank: u8,
    pub verdict: Verdict,
    pub factors: [(FactorKey, u8); FACTOR_COUNT],
    pub cafes: u32,
    pub restaurants: u32,
    pub competitors: u32,
    pub potential_customers: u32,
}

impl AreaFact {
    #[must_use]
    pub fn of(area: &ScoredArea) -> Self {
        Self {
            id: area.id,
            name: area.name.clone(),
            score: area.score,
            rank: area.rank.get(),
            verdict: area.verdict,
            factors: FactorKey::ALL
                .map(|key| (key, FactorReading::of(&area.facts.factors, key).value)),
            cafes: area.counts.cafe,
            restaurants: area.counts.restaurant,
            competitors: area.facts.competitors,
            potential_customers: area.facts.potential_customers,
        }
    }

    #[must_use]
    pub fn from_detail(detail: &AreaDetail) -> Self {
        Self {
            id: detail.summary.id,
            name: detail.summary.name.clone(),
            score: detail.summary.score,
            rank: detail.summary.rank.get(),
            verdict: detail.summary.verdict,
            factors: detail.factors.map(|factor| (factor.key, factor.value)),
            cafes: detail.summary.counts.cafe,
            restaurants: detail.summary.counts.restaurant,
            competitors: detail.competitors,
            potential_customers: detail.potential_customers,
        }
    }

    #[must_use]
    pub fn factor(&self, key: FactorKey) -> u8 {
        self.factors[key.index()].1
    }

    #[must_use]
    pub fn ranked_factors(&self) -> [(FactorKey, u8); FACTOR_COUNT] {
        let mut ranked = DISPLAY_ORDER.map(|key| (key, self.factor(key)));
        ranked.sort_by_key(|(_, value)| Reverse(*value));
        ranked
    }

    #[must_use]
    pub const fn businesses(&self, profile: Profile) -> u32 {
        match profile {
            Profile::Coffee => self.cafes,
            Profile::Eatery => self.restaurants,
        }
    }

    #[must_use]
    pub fn to_json(&self) -> Value {
        let factors: Map<String, Value> = self
            .factors
            .iter()
            .map(|(key, value)| (factor_label(*key).to_owned(), json!(value)))
            .collect();
        json!({
            "kecamatan": self.name,
            "skor": self.score,
            "peringkat_dari_30": self.rank,
            "penilaian": self.verdict.label(),
            "faktor_0_sampai_100": factors,
            "jumlah_kafe": self.cafes,
            "jumlah_restoran": self.restaurants,
            "pesaing": self.competitors,
            "calon_pelanggan": self.potential_customers,
        })
    }
}
