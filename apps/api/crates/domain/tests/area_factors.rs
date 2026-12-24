use pandu_domain::area::factors::{FACTOR_MAX_SCALED, FACTOR_SCALE};
use pandu_domain::area::{FactorError, FactorKey, FactorSet};

fn max_scaled() -> i64 {
    i64::from(FACTOR_MAX_SCALED)
}

#[test]
fn scale_is_ten_thousand_per_point() {
    assert_eq!(FACTOR_SCALE, 10_000);
    assert_eq!(FACTOR_MAX_SCALED, 1_000_000);
}

#[test]
fn keys_are_the_six_prototype_codes_in_order() {
    let codes: Vec<&str> = FactorKey::ALL.iter().map(|key| key.code()).collect();
    assert_eq!(codes, ["D", "F", "P", "K", "A", "G"]);
}

#[test]
fn key_indexes_follow_the_declared_order() {
    for (position, key) in FactorKey::ALL.into_iter().enumerate() {
        assert_eq!(key.index(), position);
    }
}

#[test]
fn scaled_values_are_read_back_by_key() {
    let factors = FactorSet::from_scaled([379_310, 206_897, 820_179, 344_828, 465_517, 655_172])
        .expect("inside range");
    let read: Vec<u32> = FactorKey::ALL.iter().map(|key| factors.get(*key)).collect();
    assert_eq!(read, [379_310, 206_897, 820_179, 344_828, 465_517, 655_172]);
}

#[test]
fn both_ends_of_the_range_are_accepted() {
    let lowest = FactorSet::from_scaled([0; 6]).expect("zero is valid");
    let highest = FactorSet::from_scaled([max_scaled(); 6]).expect("one hundred points is valid");
    assert_eq!(lowest.get(FactorKey::Demand), 0);
    assert_eq!(highest.get(FactorKey::Attractors), FACTOR_MAX_SCALED);
}

#[test]
fn the_smallest_step_above_the_range_is_rejected_with_its_key() {
    let error = FactorSet::from_scaled([0, 0, 0, 0, max_scaled() + 1, 0]).expect_err("too high");
    assert_eq!(
        error,
        FactorError::OutOfRange {
            key: FactorKey::Access,
            value: max_scaled() + 1
        }
    );
}

#[test]
fn negative_values_are_rejected() {
    let error = FactorSet::from_scaled([-1, 0, 0, 0, 0, 0]).expect_err("negative");
    assert_eq!(
        error,
        FactorError::OutOfRange {
            key: FactorKey::Demand,
            value: -1
        }
    );
}

#[test]
fn extreme_integers_are_rejected_without_wrapping() {
    assert!(FactorSet::from_scaled([i64::MAX, 0, 0, 0, 0, 0]).is_err());
    assert!(FactorSet::from_scaled([0, i64::MIN, 0, 0, 0, 0]).is_err());
    assert!(FactorSet::from_scaled([0, 0, i64::from(u32::MAX), 0, 0, 0]).is_err());
    assert!(FactorSet::from_scaled([0, 0, 0, i64::from(u32::MAX) + 1, 0, 0]).is_err());
    assert!(FactorSet::from_scaled([0, 0, 0, 0, 0, i64::from(u32::MAX) + 357]).is_err());
}

#[test]
fn the_first_invalid_key_is_reported() {
    let error =
        FactorSet::from_scaled([0, 2_000_000, 0, 0, 0, 3_000_000]).expect_err("two invalid");
    assert_eq!(
        error,
        FactorError::OutOfRange {
            key: FactorKey::Fit,
            value: 2_000_000
        }
    );
}

#[test]
fn error_message_names_the_factor_in_indonesian() {
    let error = FactorSet::from_scaled([0, 0, 0, 1_500_000, 0, 0]).expect_err("too high");
    assert_eq!(error.to_string(), "faktor K di luar rentang 0 sampai 100");
}
