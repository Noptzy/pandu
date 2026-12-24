use pandu_domain::StorageError;
use pandu_domain::area::FactorKey;
use pandu_infrastructure::db::repository::area_mapper::{scaled_km2, to_record};
use pandu_infrastructure::db::repository::area_rows::{AreaRow, FactorRow};

fn area_row() -> AreaRow {
    AreaRow {
        id: 4,
        name: "Coblong".to_owned(),
        population: 120_000,
        area_m2: 7_300_000,
        count_cafe: 10,
        count_restaurant: 20,
        count_snack: 5,
    }
}

fn factor_row() -> FactorRow {
    FactorRow {
        area_id: 4,
        factor_d: 123_456,
        factor_f: 0,
        factor_p: 1_000_000,
        factor_k: 500_000,
        factor_a: 250_000,
        factor_g: 999_999,
        confidence: "Tinggi".to_owned(),
        competitors: 12,
        competitors_certain: 9,
        potential_customers: 64_860,
        reasons: vec!["a".to_owned(), "b".to_owned()],
        risks: Vec::new(),
    }
}

fn is_corrupt<T>(result: Result<T, StorageError>) -> bool {
    result.is_err_and(|error| matches!(error, StorageError::Corrupt(_)))
}

#[test]
fn maps_every_column_of_a_valid_pair() {
    let record = to_record(area_row(), factor_row()).expect("valid rows");
    assert_eq!(record.id, 4);
    assert_eq!(record.name, "Coblong");
    assert_eq!(record.population, 120_000);
    assert_eq!(record.area_km2_scaled, 7_300_000);
    assert_eq!(record.counts.cafe, 10);
    assert_eq!(record.counts.restaurant, 20);
    assert_eq!(record.counts.snack, 5);
    assert_eq!(record.facts.confidence, "Tinggi");
    assert_eq!(record.facts.competitors, 12);
    assert_eq!(record.facts.competitors_certain, 9);
    assert_eq!(record.facts.potential_customers, 64_860);
    assert_eq!(record.facts.reasons, ["a", "b"]);
    assert_eq!(record.facts.risks.len(), 0);
}

#[test]
fn factor_columns_land_on_the_matching_factor_keys() {
    let record = to_record(area_row(), factor_row()).expect("valid rows");
    let factors = record.facts.factors;
    assert_eq!(factors.get(FactorKey::Demand), 123_456);
    assert_eq!(factors.get(FactorKey::Fit), 0);
    assert_eq!(factors.get(FactorKey::Purchasing), 1_000_000);
    assert_eq!(factors.get(FactorKey::Competition), 500_000);
    assert_eq!(factors.get(FactorKey::Access), 250_000);
    assert_eq!(factors.get(FactorKey::Attractors), 999_999);
}

#[test]
fn a_factor_outside_zero_to_one_million_is_corrupt() {
    for value in [-1, 1_000_001, i32::MAX, i32::MIN] {
        let mut factor = factor_row();
        factor.factor_g = value;
        assert!(is_corrupt(to_record(area_row(), factor)), "{value}");
    }
}

#[test]
fn a_negative_count_is_corrupt() {
    let edits: [fn(&mut AreaRow, &mut FactorRow); 6] = [
        |area, _| area.population = -1,
        |area, _| area.count_cafe = -1,
        |area, _| area.count_restaurant = -1,
        |area, _| area.count_snack = -1,
        |_, factor| factor.competitors = -1,
        |_, factor| factor.potential_customers = -1,
    ];
    for edit in edits {
        let (mut area, mut factor) = (area_row(), factor_row());
        edit(&mut area, &mut factor);
        assert!(is_corrupt(to_record(area, factor)));
    }
    let (area, mut factor) = (area_row(), factor_row());
    factor.competitors_certain = -1;
    assert!(is_corrupt(to_record(area, factor)));
}

#[test]
fn the_extremes_of_valid_columns_are_accepted() {
    let mut area = area_row();
    area.population = 0;
    area.count_cafe = i32::MAX;
    let mut factor = factor_row();
    factor.factor_d = 0;
    factor.potential_customers = i32::MAX;
    let record = to_record(area, factor).expect("zero and max are valid");
    assert_eq!(record.population, 0);
    assert_eq!(record.counts.cafe, 2_147_483_647);
}

#[test]
fn an_area_in_negative_square_meters_is_corrupt() {
    for value in [-1, -7_300_000, i64::MIN] {
        assert!(is_corrupt(scaled_km2(1, value)), "{value}");
    }
}

#[test]
fn square_meters_are_the_scaled_square_kilometres() {
    for (square_meters, scaled) in [
        (0, 0),
        (1, 1),
        (6_260_000, 6_260_000),
        (i64::MAX, 9_223_372_036_854_775_807),
    ] {
        assert_eq!(scaled_km2(1, square_meters), Ok(scaled));
    }
}

#[test]
fn the_error_names_the_area_without_leaking_anything_else() {
    let mut area = area_row();
    area.area_m2 = -5;
    let error = to_record(area, factor_row()).expect_err("NaN area");
    assert_eq!(
        error,
        StorageError::Corrupt("area 4: luas tidak valid".to_owned())
    );
}
