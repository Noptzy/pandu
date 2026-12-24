use pandu_domain::area::{AreaScore, FactorSet, ProfileWeights, Verdict};

fn score_at(scaled_demand: i64) -> AreaScore {
    let weights = ProfileWeights::new([100, 0, 0, 0, 0, 0]).expect("total is one hundred");
    let factors = FactorSet::from_scaled([scaled_demand, 0, 0, 0, 0, 0]).expect("inside range");
    AreaScore::compute(&factors, &weights)
}

#[test]
fn eighty_and_above_is_very_promising() {
    for scaled in [800_000, 800_001, 999_999, 1_000_000] {
        assert_eq!(
            Verdict::from_score(score_at(scaled)),
            Verdict::VeryPromising,
            "{scaled}"
        );
    }
}

#[test]
fn sixty_five_up_to_eighty_is_promising() {
    for scaled in [650_000, 650_001, 799_999] {
        assert_eq!(
            Verdict::from_score(score_at(scaled)),
            Verdict::Promising,
            "{scaled}"
        );
    }
}

#[test]
fn fifty_up_to_sixty_five_needs_a_field_check() {
    for scaled in [500_000, 500_001, 649_999] {
        assert_eq!(
            Verdict::from_score(score_at(scaled)),
            Verdict::NeedsFieldCheck,
            "{scaled}"
        );
    }
}

#[test]
fn below_fifty_is_not_promising() {
    for scaled in [0, 1, 499_999] {
        assert_eq!(
            Verdict::from_score(score_at(scaled)),
            Verdict::NotPromising,
            "{scaled}"
        );
    }
}

#[test]
fn a_score_that_only_rounds_up_to_a_threshold_keeps_the_lower_verdict() {
    let almost = score_at(495_000);
    assert_eq!(almost.rounded(), 50);
    assert_eq!(Verdict::from_score(almost), Verdict::NotPromising);
    let almost_eighty = score_at(795_000);
    assert_eq!(almost_eighty.rounded(), 80);
    assert_eq!(Verdict::from_score(almost_eighty), Verdict::Promising);
}

#[test]
fn the_verdict_reads_the_exact_sum_of_mixed_factors() {
    let weights = ProfileWeights::new([20, 20, 10, 20, 15, 15]).expect("total is one hundred");
    let at_threshold = FactorSet::from_scaled([800_000; 6]).expect("inside range");
    let just_below = FactorSet::from_scaled([800_000, 800_000, 800_000, 800_000, 800_000, 799_999])
        .expect("inside range");
    assert_eq!(
        Verdict::from_score(AreaScore::compute(&at_threshold, &weights)),
        Verdict::VeryPromising
    );
    assert_eq!(
        Verdict::from_score(AreaScore::compute(&just_below, &weights)),
        Verdict::Promising
    );
}

#[test]
fn labels_are_the_prototype_wording() {
    assert_eq!(Verdict::VeryPromising.label(), "Sangat potensial");
    assert_eq!(Verdict::Promising.label(), "Potensial");
    assert_eq!(Verdict::NeedsFieldCheck.label(), "Perlu cek lapangan");
    assert_eq!(Verdict::NotPromising.label(), "Kurang potensial");
}
