use pandu_application::area::scoring::score_areas;
use pandu_application::area::{AreaDetail, AreaSummary};
use pandu_domain::area::{AreaScore, FactorKey, Profile, ProfileWeights};
use pandu_testkit::{area_record, thirty_area_records};

fn weights() -> ProfileWeights {
    ProfileWeights::default_for(Profile::Coffee)
}

#[test]
fn a_summary_copies_the_scored_numbers() {
    let board = score_areas(Profile::Coffee, thirty_area_records()).expect("valid records");
    let area = &board[0];
    let summary = AreaSummary::from(area);
    assert_eq!(summary.id, area.id);
    assert_eq!(summary.name, area.name);
    assert_eq!(summary.score, area.score);
    assert_eq!(summary.rank, area.rank);
    assert_eq!(summary.verdict, area.verdict);
    assert_eq!(summary.density_per_km2, area.density_per_km2);
    assert_eq!(summary.density_rank, area.density_rank);
    assert_eq!(summary.area_km2_scaled, area.area_km2_scaled);
    assert_eq!(summary.counts, area.counts);
}

#[test]
fn a_detail_wraps_the_summary_and_the_raw_facts() {
    let board = score_areas(Profile::Coffee, thirty_area_records()).expect("valid records");
    let area = &board[3];
    let detail = AreaDetail::new(area, &weights());
    assert_eq!(detail.summary, AreaSummary::from(area));
    assert_eq!(detail.population, area.population);
    assert_eq!(detail.reasons, area.facts.reasons);
    assert_eq!(detail.risks, area.facts.risks);
}

#[test]
fn factor_readings_are_rounded_to_whole_points_in_domain_order() {
    let record = area_record(1, "Alfa", [44_999, 45_000, 995_000, 1_000_000, 0, 5_000]);
    let board = score_areas(Profile::Coffee, vec![record]).expect("valid records");
    let detail = AreaDetail::new(&board[0], &weights());
    let readings: Vec<(FactorKey, u8)> = detail
        .factors
        .iter()
        .map(|reading| (reading.key, reading.value))
        .collect();
    assert_eq!(
        readings,
        [
            (FactorKey::Demand, 4),
            (FactorKey::Fit, 5),
            (FactorKey::Purchasing, 100),
            (FactorKey::Competition, 100),
            (FactorKey::Access, 0),
            (FactorKey::Attractors, 1),
        ]
    );
}

#[test]
fn empty_reasons_and_risks_stay_empty() {
    let mut record = area_record(1, "Alfa", [500_000; 6]);
    record.facts.reasons.clear();
    record.facts.risks.clear();
    let board = score_areas(Profile::Coffee, vec![record]).expect("valid records");
    let detail = AreaDetail::new(&board[0], &weights());
    assert_eq!(detail.reasons.len(), 0);
    assert_eq!(detail.risks.len(), 0);
}

#[test]
fn each_factor_carries_its_weight_in_domain_order() {
    let board = score_areas(Profile::Coffee, thirty_area_records()).expect("valid records");
    let detail = AreaDetail::new(&board[0], &weights());
    let pairs: Vec<(FactorKey, u32)> = detail
        .factors
        .iter()
        .map(|factor| (factor.key, factor.weight))
        .collect();
    let expected: Vec<(FactorKey, u32)> = FactorKey::ALL
        .into_iter()
        .map(|key| (key, weights().get(key)))
        .collect();
    assert_eq!(pairs, expected);
}

#[test]
fn contributions_are_exact_hundredths_of_a_point() {
    let record = area_record(1, "Alfa", [379_310, 500_000, 1_000_000, 0, 5_000, 995_000]);
    let board = score_areas(Profile::Coffee, vec![record]).expect("valid records");
    let detail = AreaDetail::new(&board[0], &weights());
    let hundredths: Vec<u32> = detail
        .factors
        .iter()
        .map(|factor| factor.contribution_hundredths)
        .collect();
    assert_eq!(hundredths, [759, 1_000, 1_000, 0, 8, 1_493]);
}

#[test]
fn contributions_add_up_to_the_exact_score_within_rounding_error() {
    let board = score_areas(Profile::Coffee, thirty_area_records()).expect("valid records");
    for area in &board {
        let detail = AreaDetail::new(area, &weights());
        let total: u32 = detail
            .factors
            .iter()
            .map(|factor| factor.contribution_hundredths)
            .sum();
        let exact = AreaScore::compute(&area.facts.factors, &weights()).exact() / 10_000;
        assert!(total.abs_diff(exact) <= 3, "{} {total} {exact}", area.name);
    }
}

#[test]
fn the_extremes_give_zero_and_the_full_weight() {
    let low = area_record(1, "Rendah", [0; 6]);
    let high = area_record(2, "Tinggi", [1_000_000; 6]);
    let board = score_areas(Profile::Coffee, vec![low, high]).expect("valid records");
    let totals: Vec<u32> = board
        .iter()
        .map(|area| {
            AreaDetail::new(area, &weights())
                .factors
                .iter()
                .map(|factor| factor.contribution_hundredths)
                .sum()
        })
        .collect();
    assert_eq!(totals, [10_000, 0]);
}
