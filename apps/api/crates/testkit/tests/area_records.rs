use pandu_domain::area::FactorKey;
use pandu_testkit::{THIRTY, area_record, thirty_area_records};

#[test]
fn thirty_records_have_distinct_ids_and_names() {
    let records = thirty_area_records();
    assert_eq!(records.len(), usize::try_from(THIRTY).expect("small"));
    let mut ids: Vec<i16> = records.iter().map(|record| record.id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 30);
    let mut names: Vec<&str> = records.iter().map(|record| record.name.as_str()).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), 30);
}

#[test]
fn demand_grows_with_the_id_so_scores_never_tie() {
    let records = thirty_area_records();
    for pair in records.windows(2) {
        let lower = pair[0].facts.factors.get(FactorKey::Demand);
        let higher = pair[1].facts.factors.get(FactorKey::Demand);
        assert!(lower < higher);
    }
}

#[test]
fn a_record_keeps_the_given_identity_and_factors() {
    let record = area_record(7, "Alfa", [0, 10_000, 20_000, 30_000, 40_000, 1_000_000]);
    assert_eq!(record.id, 7);
    assert_eq!(record.name, "Alfa");
    assert_eq!(record.facts.factors.get(FactorKey::Attractors), 1_000_000);
    assert_eq!(record.facts.factors.get(FactorKey::Demand), 0);
}

#[test]
#[should_panic(expected = "fixture factors are valid")]
fn a_factor_above_one_hundred_is_refused() {
    let record = area_record(1, "Alfa", [1_000_001, 0, 0, 0, 0, 0]);
    assert_eq!(record.id, 1);
}
