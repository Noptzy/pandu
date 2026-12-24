mod common;

use common::{Fixture, fixtures, integer, read_json};
use pandu_domain::area::score::POINT;
use pandu_domain::area::{
    AreaScore, FactorKey, FactorSet, Profile, ProfileWeights, Verdict, rank_areas,
};

fn scores(profile: Profile, rows: &[Fixture]) -> Vec<AreaScore> {
    let weights = ProfileWeights::default_for(profile);
    rows.iter()
        .map(|row| AreaScore::compute(&row.factors, &weights))
        .collect()
}

fn weights_from(values: [i64; 6]) -> ProfileWeights {
    ProfileWeights::new(values).expect("weights total one hundred")
}

fn factors_from_scaled(values: [i64; 6]) -> FactorSet {
    FactorSet::from_scaled(values).expect("factors inside range")
}

fn factors_from_points(values: [i64; 6]) -> FactorSet {
    factors_from_scaled(values.map(|points| points * 10_000))
}

#[test]
fn default_weights_match_the_prototype_seed() {
    let seed = read_json("../testkit/fixtures/default-weights.json");
    for profile in Profile::ALL {
        let values = FactorKey::ALL.map(|key| integer(&seed[profile.as_str()][key.code()]));
        assert_eq!(weights_from(values), ProfileWeights::default_for(profile));
    }
}

#[test]
fn every_score_equals_the_golden_value() {
    for profile in Profile::ALL {
        let rows = fixtures(profile);
        assert_eq!(rows.len(), 30);
        for (row, score) in rows.iter().zip(scores(profile, &rows)) {
            assert_eq!(
                score.rounded(),
                row.golden_score,
                "{} {}",
                profile.as_str(),
                row.name
            );
        }
    }
}

#[test]
fn every_rank_equals_the_golden_rank() {
    for profile in Profile::ALL {
        let rows = fixtures(profile);
        let ranks = rank_areas(&scores(profile, &rows)).expect("thirty areas");
        for (row, rank) in rows.iter().zip(ranks) {
            assert_eq!(
                rank.get(),
                row.golden_rank,
                "{} {}",
                profile.as_str(),
                row.name
            );
        }
    }
}

#[test]
fn kiaracondong_is_first_for_coffee() {
    let rows = fixtures(Profile::Coffee);
    let ranks = rank_areas(&scores(Profile::Coffee, &rows)).expect("thirty areas");
    let first = rows
        .iter()
        .zip(ranks)
        .find(|(_, rank)| rank.get() == 1)
        .map(|(row, _)| row.name.as_str());
    assert_eq!(first, Some("Kiaracondong"));
}

#[test]
fn verdict_labels_equal_the_prototype_labels() {
    for profile in Profile::ALL {
        let rows = fixtures(profile);
        for (row, score) in rows.iter().zip(scores(profile, &rows)) {
            assert_eq!(
                Verdict::from_score(score).label(),
                row.label,
                "{} {}",
                profile.as_str(),
                row.name
            );
        }
    }
}

#[test]
fn rounding_goes_half_up_on_the_exact_weighted_sum() {
    let weights = weights_from([100, 0, 0, 0, 0, 0]);
    let below = AreaScore::compute(&factors_from_scaled([494_999, 0, 0, 0, 0, 0]), &weights);
    let at_half = AreaScore::compute(&factors_from_scaled([495_000, 0, 0, 0, 0, 0]), &weights);
    assert_eq!((below.exact(), below.rounded()), (49_499_900, 49));
    assert_eq!((at_half.exact(), at_half.rounded()), (49_500_000, 50));
}

#[test]
fn decimals_in_the_factors_reach_the_exact_sum() {
    let weights = weights_from([20, 20, 10, 20, 15, 15]);
    let factors = factors_from_scaled([379_310, 206_897, 820_179, 344_828, 465_517, 655_172]);
    let score = AreaScore::compute(&factors, &weights);
    let products = [
        7_586_200, 4_137_940, 8_201_790, 6_896_560, 6_982_755, 9_827_580,
    ];
    assert_eq!(score.exact(), products.iter().sum::<u32>());
    assert_eq!((score.exact(), score.rounded()), (43_632_825, 44));
}

#[test]
fn score_is_the_weighted_sum_divided_by_one_hundred() {
    let weights = weights_from([20, 20, 10, 20, 15, 15]);
    let score = AreaScore::compute(&factors_from_points([40, 30, 80, 60, 20, 100]), &weights);
    assert_eq!(score.exact(), 52 * POINT);
    assert_eq!(score.rounded(), 52);
}

#[test]
fn extreme_factors_stay_between_zero_and_one_hundred() {
    let weights = ProfileWeights::default_for(Profile::Coffee);
    let lowest = AreaScore::compute(&factors_from_points([0; 6]), &weights);
    let highest = AreaScore::compute(&factors_from_points([100; 6]), &weights);
    assert_eq!((lowest.exact(), lowest.rounded()), (0, 0));
    assert_eq!((highest.exact(), highest.rounded()), (100 * POINT, 100));
}

#[test]
fn single_weight_makes_the_score_equal_that_factor() {
    let weights = weights_from([0, 0, 0, 100, 0, 0]);
    let score = AreaScore::compute(&factors_from_points([5, 6, 7, 83, 9, 10]), &weights);
    assert_eq!(score.rounded(), 83);
    assert_eq!(score.competition_factor(), 830_000);
}

#[test]
fn custom_weights_that_do_not_total_one_hundred_never_reach_scoring() {
    assert!(ProfileWeights::new([20, 20, 10, 20, 15, 14]).is_err());
    assert!(ProfileWeights::new([20, 20, 10, 20, 15, 16]).is_err());
    assert!(ProfileWeights::new([0; 6]).is_err());
}

#[test]
fn factors_outside_zero_to_one_hundred_never_reach_scoring() {
    assert!(FactorSet::from_scaled([1_000_001, 0, 0, 0, 0, 0]).is_err());
    assert!(FactorSet::from_scaled([0, 0, 0, 0, 0, -1]).is_err());
}
