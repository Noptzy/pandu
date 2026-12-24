use pandu_bootstrap::seed_model::{FACTOR_MAX_UNITS, area_square_meters, factor_units};

#[test]
fn scales_a_plain_integer() {
    assert_eq!(factor_units(100.0), Some(1_000_000));
    assert_eq!(factor_units(37.0), Some(370_000));
}

#[test]
fn scales_a_decimal_with_four_places() {
    assert_eq!(factor_units(37.931), Some(379_310));
    assert_eq!(factor_units(99.9999), Some(999_999));
    assert_eq!(factor_units(0.0001), Some(1));
}

#[test]
fn accepts_both_ends_of_the_range() {
    assert_eq!(factor_units(0.0), Some(0));
    assert_eq!(factor_units(100.0), Some(FACTOR_MAX_UNITS));
}

#[test]
fn rounds_half_away_from_zero() {
    assert_eq!(factor_units(0.00005), Some(1));
    assert_eq!(factor_units(0.00004), Some(0));
    assert_eq!(factor_units(12.00015), Some(120_002));
}

#[test]
fn treats_negative_zero_as_zero() {
    assert_eq!(factor_units(-0.0), Some(0));
}

#[test]
fn rejects_values_below_zero() {
    assert_eq!(factor_units(-0.0001), None);
    assert_eq!(factor_units(-1.0), None);
}

#[test]
fn rejects_values_above_one_hundred() {
    assert_eq!(factor_units(100.0001), None);
    assert_eq!(factor_units(1e12), None);
}

#[test]
fn rejects_values_that_are_not_finite() {
    assert_eq!(factor_units(f64::NAN), None);
    assert_eq!(factor_units(f64::INFINITY), None);
    assert_eq!(factor_units(f64::NEG_INFINITY), None);
}

#[test]
fn converts_square_kilometers_to_square_meters() {
    assert_eq!(area_square_meters(6.26), Some(6_260_000));
    assert_eq!(area_square_meters(2.64), Some(2_640_000));
    assert_eq!(area_square_meters(1.0), Some(1_000_000));
}

#[test]
fn keeps_six_decimals_of_a_square_kilometer() {
    assert_eq!(area_square_meters(0.000_001), Some(1));
    assert_eq!(area_square_meters(0.000_000_4), None);
}

#[test]
fn rejects_an_area_size_of_zero_or_less() {
    assert_eq!(area_square_meters(0.0), None);
    assert_eq!(area_square_meters(-1.0), None);
}

#[test]
fn rejects_an_area_size_that_is_not_finite_or_too_large() {
    assert_eq!(area_square_meters(f64::NAN), None);
    assert_eq!(area_square_meters(f64::INFINITY), None);
    assert_eq!(area_square_meters(1e20), None);
}
