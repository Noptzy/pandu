use pandu_domain::production::{Criterion, Preset, RawMetrics, SawError, normalise, rank};

fn metrics(values: [f64; 6]) -> RawMetrics {
    RawMetrics::new(values).expect("sample metrics are valid")
}

fn column(items: &[RawMetrics], criterion: Criterion) -> Vec<f64> {
    normalise(items)
        .iter()
        .map(|rating| rating.get(criterion))
        .collect()
}

#[test]
fn benefit_criteria_divide_by_the_largest_value() {
    let items = [
        metrics([40.0, 10.0, 2.0, 8.0, 1.0, 1.0]),
        metrics([20.0, 5.0, 1.0, 2.0, 1.0, 1.0]),
        metrics([10.0, 0.0, 0.5, 4.0, 1.0, 1.0]),
    ];
    assert_eq!(column(&items, Criterion::AverageSales), [1.0, 0.5, 0.25]);
    assert_eq!(column(&items, Criterion::Margin), [1.0, 0.5, 0.0]);
    assert_eq!(column(&items, Criterion::Growth), [1.0, 0.5, 0.25]);
    assert_eq!(column(&items, Criterion::StockTurnover), [1.0, 0.25, 0.5]);
}

#[test]
fn cost_criteria_divide_the_smallest_value_by_each_value() {
    let items = [
        metrics([1.0, 1.0, 1.0, 1.0, 5000.0, 0.1]),
        metrics([1.0, 1.0, 1.0, 1.0, 10000.0, 0.2]),
        metrics([1.0, 1.0, 1.0, 1.0, 20000.0, 0.4]),
    ];
    assert_eq!(column(&items, Criterion::ProductionCost), [1.0, 0.5, 0.25]);
    assert_eq!(column(&items, Criterion::SpoilageRisk), [1.0, 0.5, 0.25]);
}

#[test]
fn a_lower_cost_scores_higher_than_a_higher_cost() {
    let items = [
        metrics([1.0, 1.0, 1.0, 1.0, 9000.0, 0.3]),
        metrics([1.0, 1.0, 1.0, 1.0, 6000.0, 0.3]),
    ];
    let ratings = column(&items, Criterion::ProductionCost);
    assert!(ratings[1] > ratings[0]);
}

#[test]
fn every_rating_stays_between_zero_and_one() {
    let items = [
        metrics([3.0, 7.0, 0.0, 9.0, 4.0, 2.0]),
        metrics([9.0, 1.0, 5.0, 0.0, 8.0, 0.0]),
        metrics([0.0, 4.0, 5.0, 3.0, 1.0, 6.0]),
    ];
    for rating in normalise(&items) {
        for criterion in Criterion::ALL {
            assert!((0.0..=1.0).contains(&rating.get(criterion)));
        }
    }
}

#[test]
fn a_criterion_where_every_item_is_equal_rates_everyone_one_without_dividing_by_zero() {
    let items = [
        metrics([5.0, 8.0, 2.0, 3.0, 7.0, 4.0]),
        metrics([5.0, 8.0, 2.0, 3.0, 7.0, 4.0]),
    ];
    for criterion in Criterion::ALL {
        assert_eq!(column(&items, criterion), [1.0, 1.0], "{criterion:?}");
    }
}

#[test]
fn a_benefit_criterion_that_is_zero_everywhere_rates_everyone_zero() {
    let items = [
        metrics([0.0, 1.0, 1.0, 1.0, 1.0, 1.0]),
        metrics([0.0, 2.0, 1.0, 1.0, 1.0, 1.0]),
    ];
    assert_eq!(column(&items, Criterion::AverageSales), [0.0, 0.0]);
}

#[test]
fn a_cost_of_zero_is_the_best_and_never_divides_by_zero() {
    let items = [
        metrics([1.0, 1.0, 1.0, 1.0, 0.0, 0.0]),
        metrics([1.0, 1.0, 1.0, 1.0, 5.0, 0.0]),
        metrics([1.0, 1.0, 1.0, 1.0, 0.0, 0.5]),
    ];
    assert_eq!(column(&items, Criterion::ProductionCost), [1.0, 0.0, 1.0]);
    assert_eq!(column(&items, Criterion::SpoilageRisk), [1.0, 1.0, 0.0]);
}

#[test]
fn a_single_item_rates_one_on_every_criterion_with_positive_values() {
    let ratings = normalise(&[metrics([3.0, 4.0, 5.0, 6.0, 7.0, 8.0])]);
    assert_eq!(ratings.len(), 1);
    for criterion in Criterion::ALL {
        assert_eq!(ratings[0].get(criterion), 1.0);
    }
}

#[test]
fn an_empty_menu_normalises_to_nothing() {
    assert_eq!(normalise(&[]), []);
}

#[test]
fn zero_sales_everywhere_do_not_break_the_ranking() {
    let items = [
        metrics([0.0, 5.0, 1.0, 0.0, 3.0, 0.0]),
        metrics([0.0, 9.0, 1.0, 0.0, 3.0, 0.0]),
    ];
    let ranked = rank(&Preset::BestSelling.weights(), &normalise(&items));
    assert!(ranked.iter().all(|item| item.score.is_finite()));
    assert_eq!(ranked[0].index, 1);
}

#[test]
fn very_large_values_normalise_without_overflow() {
    let items = [
        metrics([f64::MAX, 1.0, 1.0, 1.0, f64::MAX, 1.0]),
        metrics([f64::MAX / 2.0, 1.0, 1.0, 1.0, f64::MAX / 2.0, 1.0]),
    ];
    assert_eq!(column(&items, Criterion::AverageSales), [1.0, 0.5]);
    assert_eq!(column(&items, Criterion::ProductionCost), [0.5, 1.0]);
}

#[test]
fn raw_values_can_be_read_back_by_criterion() {
    let item = metrics([1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
    assert_eq!(item.get(Criterion::StockTurnover), 4.0);
}

#[test]
fn a_negative_raw_value_is_rejected_with_its_criterion() {
    assert_eq!(
        RawMetrics::new([1.0, 1.0, -0.5, 1.0, 1.0, 1.0]),
        Err(SawError::Negative(Criterion::Growth))
    );
    assert_eq!(
        RawMetrics::new([f64::MIN, 0.0, 0.0, 0.0, 0.0, 0.0]),
        Err(SawError::Negative(Criterion::AverageSales))
    );
}

#[test]
fn nan_and_infinite_raw_values_are_rejected() {
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            RawMetrics::new([1.0, 1.0, 1.0, 1.0, value, 1.0]),
            Err(SawError::NotFinite(Criterion::ProductionCost))
        );
    }
}

#[test]
fn zero_raw_values_are_accepted() {
    assert!(RawMetrics::new([0.0; 6]).is_ok());
}

#[test]
fn error_messages_name_the_criterion_in_indonesian() {
    let negative = RawMetrics::new([-1.0, 0.0, 0.0, 0.0, 0.0, 0.0]).expect_err("negative");
    assert_eq!(negative.to_string(), "nilai jual tidak boleh negatif");
    let rating = SawError::RatingOutOfRange(Criterion::SpoilageRisk);
    assert_eq!(
        rating.to_string(),
        "nilai ternormalisasi basi harus antara 0 dan 1"
    );
}
