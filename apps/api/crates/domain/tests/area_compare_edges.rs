use pandu_domain::area::{
    AreaScore, CompareEntry, CompareError, FactorKey, FactorReading, FactorSet, Profile,
    ProfileWeights, compare_areas,
};

fn demand_entry(name: &str, scaled: [i64; 6]) -> CompareEntry {
    let weights = ProfileWeights::new([100, 0, 0, 0, 0, 0]).expect("total is one hundred");
    let factors = FactorSet::from_scaled(scaled).expect("inside range");
    CompareEntry::new(name, factors, AreaScore::compute(&factors, &weights)).expect("named")
}

fn points(values: [i64; 6]) -> [i64; 6] {
    values.map(|value| value * 10_000)
}

fn synthetic_summary(scaled: [i64; 6]) -> String {
    let entries = [demand_entry("Alfa", scaled), demand_entry("Beta", [0; 6])];
    compare_areas(&entries).expect("valid pair").summary
}

#[test]
fn tied_factors_follow_the_prototype_order_not_the_factor_order() {
    assert_eq!(
        synthetic_summary(points([10, 20, 90, 90, 30, 40])),
        "Alfa unggul dengan skor 10. Paling kuat di persaingan (90), paling lemah di permintaan (10)."
    );
    assert_eq!(
        synthetic_summary(points([90, 20, 5, 30, 5, 5])),
        "Alfa unggul dengan skor 90. Paling kuat di permintaan (90), paling lemah di akses (5)."
    );
}

#[test]
fn six_equal_factors_name_demand_twice() {
    assert_eq!(
        synthetic_summary(points([50; 6])),
        "Alfa unggul dengan skor 50. Paling kuat di permintaan (50), paling lemah di permintaan (50)."
    );
}

#[test]
fn strongest_and_weakest_use_the_values_shown_to_the_user() {
    assert_eq!(
        synthetic_summary([796_000, 804_000, 800_000, 794_000, 785_000, 790_000]),
        "Alfa unggul dengan skor 80. Paling kuat di permintaan (80), paling lemah di persaingan (79)."
    );
}

#[test]
fn shown_values_round_half_up_at_the_boundary() {
    let full = 1_000_000;
    assert_eq!(
        synthetic_summary([full, full, full, full, 784_999, full]),
        "Alfa unggul dengan skor 100. Paling kuat di permintaan (100), paling lemah di akses (78)."
    );
    assert_eq!(
        synthetic_summary([full, full, full, full, 785_000, full]),
        "Alfa unggul dengan skor 100. Paling kuat di permintaan (100), paling lemah di akses (79)."
    );
}

#[test]
fn equal_rounded_scores_tie_even_when_the_exact_scores_differ() {
    let entries = [
        demand_entry("Alfa", [540_000, 0, 0, 0, 0, 0]),
        demand_entry("Beta", [544_000, 0, 0, 0, 0, 0]),
    ];
    let result = compare_areas(&entries).expect("valid pair");
    assert_eq!(result.winner_name, "Alfa");
    assert_eq!(result.winner_score, 54);
}

#[test]
fn zero_one_or_four_areas_are_rejected() {
    let all = ["Alfa", "Beta", "Gama", "Delta"].map(|name| demand_entry(name, [0; 6]));
    for count in [0, 1, 4] {
        assert_eq!(
            compare_areas(&all[..count]),
            Err(CompareError::AreaCount(count))
        );
    }
    assert!(compare_areas(&all[..2]).is_ok());
    assert!(compare_areas(&all[..3]).is_ok());
}

#[test]
fn duplicate_areas_are_rejected() {
    let triple = [
        demand_entry("Coblong", [0; 6]),
        demand_entry("Lengkong", [0; 6]),
        demand_entry("Coblong", [0; 6]),
    ];
    assert_eq!(
        compare_areas(&triple),
        Err(CompareError::Duplicate("Coblong".to_owned()))
    );
    let pair = [
        demand_entry("Lengkong", [0; 6]),
        demand_entry("Lengkong", [0; 6]),
    ];
    assert_eq!(
        compare_areas(&pair),
        Err(CompareError::Duplicate("Lengkong".to_owned()))
    );
}

#[test]
fn names_are_trimmed_so_padded_duplicates_are_caught() {
    let first = demand_entry("Coblong", [0; 6]);
    let second = demand_entry("  Coblong ", [0; 6]);
    assert_eq!(second.name(), "Coblong");
    assert_eq!(
        compare_areas(&[first, second]),
        Err(CompareError::Duplicate("Coblong".to_owned()))
    );
}

#[test]
fn blank_names_are_rejected() {
    let factors = FactorSet::from_scaled([0; 6]).expect("inside range");
    let score = AreaScore::compute(&factors, &ProfileWeights::default_for(Profile::Coffee));
    for name in ["", "   "] {
        assert_eq!(
            CompareEntry::new(name, factors, score),
            Err(CompareError::BlankName)
        );
    }
}

#[test]
fn error_messages_are_plain_indonesian() {
    assert_eq!(
        CompareError::AreaCount(4).to_string(),
        "perbandingan butuh 2 sampai 3 area, bukan 4"
    );
    assert_eq!(
        CompareError::Duplicate("Coblong".to_owned()).to_string(),
        "area Coblong dipilih lebih dari sekali"
    );
    assert_eq!(
        CompareError::BlankName.to_string(),
        "nama area tidak boleh kosong"
    );
}

#[test]
fn a_reading_rounds_the_scaled_factor_half_up_into_zero_to_one_hundred() {
    let factors = FactorSet::from_scaled([44_999, 45_000, 995_000, 1_000_000, 0, 5_000])
        .expect("inside range");
    let values = FactorKey::ALL.map(|key| FactorReading::of(&factors, key).value);
    assert_eq!(values, [4, 5, 100, 100, 0, 1]);
    assert_eq!(
        FactorReading::of(&factors, FactorKey::Purchasing),
        FactorReading {
            key: FactorKey::Purchasing,
            value: 100
        }
    );
}
