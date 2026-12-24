use pandu_application::area::FactorBreakdown;
use pandu_domain::area::{FactorKey, FactorReading};
use pandu_presentation::area::dto::{FactorHighlight, FactorName, FactorResponse};
use serde_json::{Value, json};

fn response(hundredths: u32) -> FactorResponse {
    FactorResponse::from(&FactorBreakdown {
        key: FactorKey::Demand,
        value: 38,
        weight: 20,
        contribution_hundredths: hundredths,
    })
}

fn reading(key: FactorKey, value: u8) -> FactorHighlight {
    FactorHighlight::from(FactorReading { key, value })
}

#[test]
fn every_factor_has_a_name_a_letter_and_an_indonesian_label() {
    let table = [
        (FactorKey::Demand, "demand", "D", "Permintaan"),
        (FactorKey::Fit, "fit", "F", "Kecocokan pelanggan"),
        (FactorKey::Purchasing, "purchasing", "P", "Daya beli"),
        (FactorKey::Competition, "competition", "K", "Persaingan"),
        (FactorKey::Access, "access", "A", "Akses"),
        (
            FactorKey::Attractors,
            "attractors",
            "G",
            "Penarik keramaian",
        ),
    ];

    for (key, name, code, label) in table {
        let value = serde_json::to_value(reading(key, 10)).expect("serializes");

        assert_eq!(
            value,
            json!({ "key": name, "code": code, "label": label, "value": 10 })
        );
    }
}

#[test]
fn factor_names_are_distinct_for_all_six_keys() {
    let names: Vec<Value> = FactorKey::ALL
        .into_iter()
        .map(|key| serde_json::to_value(FactorName::from(key)).expect("serializes"))
        .collect();

    for (position, first) in names.iter().enumerate() {
        assert!(!names[position + 1..].contains(first));
    }
}

#[test]
fn hundredths_of_a_point_become_decimal_points() {
    for (hundredths, points) in [
        (0, 0.0),
        (1, 0.01),
        (759, 7.59),
        (1_000, 10.0),
        (10_000, 100.0),
    ] {
        assert!((response(hundredths).contribution - points).abs() < 1e-9);
    }
}

#[test]
fn weight_and_value_are_copied_as_they_are() {
    let factor = response(759);

    assert_eq!((factor.value, factor.weight), (38, 20));
    assert_eq!((factor.code, factor.label), ("D", "Permintaan"));
}

#[test]
fn a_zero_and_a_full_reading_are_kept() {
    assert_eq!(reading(FactorKey::Access, 0).value, 0);
    assert_eq!(reading(FactorKey::Access, 100).value, 100);
}
