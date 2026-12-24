use pandu_domain::production::{Criterion, WEIGHT_TOTAL, WeightError, Weights};

fn read_all(weights: &Weights) -> Vec<u32> {
    Criterion::ALL
        .iter()
        .map(|criterion| weights.get(*criterion))
        .collect()
}

#[test]
fn weights_totalling_one_hundred_are_accepted_and_read_back_by_criterion() {
    let weights = Weights::new([35, 15, 20, 15, 5, 10]).expect("total is one hundred");
    assert_eq!(read_all(&weights), [35, 15, 20, 15, 5, 10]);
    assert_eq!(weights.get(Criterion::SpoilageRisk), 10);
    assert_eq!(weights.percentages(), [35, 15, 20, 15, 5, 10]);
}

#[test]
fn one_criterion_may_hold_everything() {
    let weights = Weights::new([0, 0, 0, 0, 100, 0]).expect("total is one hundred");
    assert_eq!(weights.get(Criterion::ProductionCost), WEIGHT_TOTAL);
}

#[test]
fn totals_below_one_hundred_are_rejected() {
    let error = Weights::new([35, 15, 20, 15, 5, 9]).expect_err("99");
    assert_eq!(error, WeightError::TotalNotOneHundred { total: 99 });
}

#[test]
fn totals_above_one_hundred_are_rejected() {
    let error = Weights::new([35, 15, 20, 15, 5, 11]).expect_err("101");
    assert_eq!(error, WeightError::TotalNotOneHundred { total: 101 });
}

#[test]
fn all_zero_weights_are_rejected() {
    let error = Weights::new([0; 6]).expect_err("zero total");
    assert_eq!(error, WeightError::TotalNotOneHundred { total: 0 });
}

#[test]
fn a_negative_weight_is_rejected_even_when_the_total_is_one_hundred() {
    let error = Weights::new([100, -1, 1, 0, 0, 0]).expect_err("negative weight");
    assert_eq!(
        error,
        WeightError::OutOfRange {
            criterion: Criterion::Margin,
            value: -1
        }
    );
}

#[test]
fn a_weight_above_one_hundred_is_rejected_with_its_criterion() {
    let error = Weights::new([0, 0, 0, 101, -1, 0]).expect_err("above range");
    assert_eq!(
        error,
        WeightError::OutOfRange {
            criterion: Criterion::StockTurnover,
            value: 101
        }
    );
}

#[test]
fn extreme_integers_are_rejected_without_overflow() {
    for value in [i64::MAX, i64::MIN, i64::from(u32::MAX) + 1] {
        let error = Weights::new([value, 0, 0, 0, 0, 0]).expect_err("out of range");
        assert_eq!(
            error,
            WeightError::OutOfRange {
                criterion: Criterion::AverageSales,
                value
            }
        );
    }
}

#[test]
fn the_prototype_slider_split_is_accepted() {
    for values in [
        [35, 15, 20, 15, 5, 10],
        [20, 35, 10, 10, 15, 10],
        [15, 15, 10, 25, 15, 20],
        [60, 40, 0, 0, 0, 0],
    ] {
        assert!(Weights::new(values).is_ok(), "{values:?}");
    }
}

#[test]
fn error_messages_name_the_problem_in_indonesian() {
    let total = Weights::new([35, 15, 20, 15, 5, 9]).expect_err("99");
    assert_eq!(total.to_string(), "total bobot 99, harus tepat 100");
    let range = Weights::new([0, 101, 0, 0, 0, 0]).expect_err("101");
    assert_eq!(
        range.to_string(),
        "bobot margin bernilai 101, harus antara 0 dan 100"
    );
}
