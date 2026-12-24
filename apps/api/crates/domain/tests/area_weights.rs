use pandu_domain::area::{FactorKey, Profile, ProfileWeights, WeightError};

fn read_all(weights: &ProfileWeights) -> Vec<u32> {
    FactorKey::ALL.iter().map(|key| weights.get(*key)).collect()
}

#[test]
fn default_weights_for_both_profiles_total_one_hundred() {
    for profile in Profile::ALL {
        let total: u32 = read_all(&ProfileWeights::default_for(profile)).iter().sum();
        assert_eq!(total, 100, "{}", profile.as_str());
    }
}

#[test]
fn default_weights_follow_the_prototype_split() {
    for profile in Profile::ALL {
        let weights = ProfileWeights::default_for(profile);
        assert_eq!(read_all(&weights), [20, 20, 10, 20, 15, 15]);
    }
}

#[test]
fn custom_weights_totalling_one_hundred_are_accepted() {
    let weights = ProfileWeights::new([50, 0, 0, 0, 0, 50]).expect("total is one hundred");
    assert_eq!(read_all(&weights), [50, 0, 0, 0, 0, 50]);
}

#[test]
fn one_weight_may_hold_everything() {
    let weights = ProfileWeights::new([0, 0, 0, 0, 100, 0]).expect("total is one hundred");
    assert_eq!(weights.get(FactorKey::Access), 100);
}

#[test]
fn totals_below_one_hundred_are_rejected() {
    let error = ProfileWeights::new([20, 20, 10, 20, 15, 14]).expect_err("99");
    assert_eq!(error, WeightError::TotalNotOneHundred { total: 99 });
}

#[test]
fn totals_above_one_hundred_are_rejected() {
    let error = ProfileWeights::new([20, 20, 10, 20, 15, 16]).expect_err("101");
    assert_eq!(error, WeightError::TotalNotOneHundred { total: 101 });
}

#[test]
fn all_zero_weights_are_rejected() {
    let error = ProfileWeights::new([0; 6]).expect_err("zero total");
    assert_eq!(error, WeightError::TotalNotOneHundred { total: 0 });
}

#[test]
fn a_negative_weight_is_rejected_even_when_the_total_is_one_hundred() {
    let error = ProfileWeights::new([100, -1, 1, 0, 0, 0]).expect_err("negative weight");
    assert_eq!(
        error,
        WeightError::OutOfRange {
            key: FactorKey::Fit,
            value: -1
        }
    );
}

#[test]
fn the_first_invalid_weight_is_reported() {
    let error = ProfileWeights::new([150, -50, 0, 0, 0, 0]).expect_err("two invalid");
    assert_eq!(
        error,
        WeightError::OutOfRange {
            key: FactorKey::Demand,
            value: 150
        }
    );
}

#[test]
fn a_single_weight_above_one_hundred_is_rejected() {
    let error = ProfileWeights::new([0, 0, 0, 0, 0, 101]).expect_err("above range");
    assert_eq!(
        error,
        WeightError::OutOfRange {
            key: FactorKey::Attractors,
            value: 101
        }
    );
}

#[test]
fn extreme_integers_are_rejected_without_overflow() {
    assert!(ProfileWeights::new([i64::MAX; 6]).is_err());
    assert!(ProfileWeights::new([i64::MIN; 6]).is_err());
    assert!(ProfileWeights::new([u32::MAX.into(), 0, 0, 0, 0, 0]).is_err());
}

#[test]
fn error_messages_are_plain_indonesian() {
    let total = ProfileWeights::new([10; 6]).expect_err("sixty");
    assert_eq!(total.to_string(), "total bobot 60, harus tepat 100");
    let range = ProfileWeights::new([0, 0, 0, 0, -3, 0]).expect_err("negative");
    assert_eq!(
        range.to_string(),
        "bobot A bernilai -3, harus antara 0 dan 100"
    );
}
