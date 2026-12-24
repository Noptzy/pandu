use pandu_domain::area::{AreaRecord, ProfileFacts};
use pandu_domain::area::{FactorSet, FnbCounts};

pub const THIRTY: i16 = 30;
const AREA_KM2_SCALED: u64 = 1_000_000;
const NEUTRAL_FACTOR: i64 = 500_000;
const DEMAND_STEP: i64 = 30_000;

#[must_use]
pub fn area_record(id: i16, name: &str, scaled_factors: [i64; 6]) -> AreaRecord {
    AreaRecord {
        id,
        name: name.to_owned(),
        population: 10_000,
        area_km2_scaled: AREA_KM2_SCALED,
        counts: FnbCounts {
            cafe: 1,
            restaurant: 1,
            snack: 1,
        },
        facts: ProfileFacts {
            factors: FactorSet::from_scaled(scaled_factors).expect("fixture factors are valid"),
            confidence: "Tinggi".to_owned(),
            competitors: 10,
            competitors_certain: 6,
            potential_customers: 5_000,
            reasons: vec!["alasan".to_owned()],
            risks: vec!["risiko".to_owned()],
        },
    }
}

#[must_use]
pub fn thirty_area_records() -> Vec<AreaRecord> {
    (1..=THIRTY)
        .map(|id| {
            let demand = i64::from(id) * DEMAND_STEP;
            let mut record = area_record(
                id,
                &format!("Area {id:02}"),
                [
                    demand,
                    NEUTRAL_FACTOR,
                    NEUTRAL_FACTOR,
                    NEUTRAL_FACTOR,
                    NEUTRAL_FACTOR,
                    NEUTRAL_FACTOR,
                ],
            );
            record.counts.cafe = u32::try_from(id).expect("ids are positive");
            record
        })
        .collect()
}
