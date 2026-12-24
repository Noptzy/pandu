use pandu_domain::production::{Criterion, Preset, Ratings, SawError, Weights, rank};

#[test]
fn an_empty_menu_gives_an_empty_ranking() {
    assert_eq!(rank(&Preset::BestSelling.weights(), &[]), []);
}

#[test]
fn one_item_ranks_first_with_its_weighted_sum() {
    let only = Ratings::new([1.0, 0.5, 0.0, 1.0, 0.25, 0.0]).expect("inside range");
    let ranked = rank(&Preset::BestSelling.weights(), &[only]);
    assert_eq!(ranked.len(), 1);
    assert_eq!((ranked[0].index, ranked[0].rank), (0, 1));
    assert_eq!(ranked[0].score.to_string(), "0.5874999999999999");
}

#[test]
fn a_zero_weight_removes_that_criterion_from_the_score() {
    let weights = Weights::new([100, 0, 0, 0, 0, 0]).expect("total is one hundred");
    let item = Ratings::new([0.4, 1.0, 1.0, 1.0, 1.0, 1.0]).expect("inside range");
    let ranked = rank(&weights, &[item]);
    assert_eq!(ranked[0].score.to_string(), "0.4");
    assert_eq!(ranked[0].contributions[Criterion::Margin.index()], 0.0);
}

#[test]
fn all_zero_ratings_score_zero() {
    let none = Ratings::new([0.0; 6]).expect("inside range");
    let ranked = rank(&Preset::Profit.weights(), &[none, none]);
    assert_eq!(ranked[0].score.to_bits(), 0.0_f64.to_bits());
    let indexes: Vec<usize> = ranked.iter().map(|item| item.index).collect();
    assert_eq!(indexes, [0, 1]);
}

#[test]
fn ratings_outside_zero_and_one_are_rejected_with_their_criterion() {
    assert_eq!(
        Ratings::new([0.0, 0.0, 1.0001, 0.0, 0.0, 0.0]),
        Err(SawError::RatingOutOfRange(Criterion::Growth))
    );
    assert_eq!(
        Ratings::new([0.0, 0.0, 0.0, 0.0, 0.0, -0.1]),
        Err(SawError::RatingOutOfRange(Criterion::SpoilageRisk))
    );
}

#[test]
fn nan_and_infinite_ratings_are_rejected() {
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            Ratings::new([value, 0.0, 0.0, 0.0, 0.0, 0.0]),
            Err(SawError::RatingOutOfRange(Criterion::AverageSales))
        );
    }
}

#[test]
fn both_ends_of_the_rating_range_are_accepted() {
    assert!(Ratings::new([0.0; 6]).is_ok());
    assert!(Ratings::new([1.0; 6]).is_ok());
}
