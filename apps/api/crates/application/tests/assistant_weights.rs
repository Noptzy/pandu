use pandu_application::assistant::ToolError;
use pandu_application::assistant::weights::{WEIGHT_NAMES, normalise};
use pandu_domain::area::{FactorKey, ProfileWeights};
use serde_json::{Value, json};

fn shares(weights: &ProfileWeights) -> Vec<u32> {
    FactorKey::ALL.iter().map(|key| weights.get(*key)).collect()
}

fn normalised(value: &Value) -> Vec<u32> {
    shares(&normalise(value).unwrap())
}

#[test]
fn fractions_become_percentages_that_add_up_to_one_hundred() {
    let weights = json!({
        "permintaan": 0.25, "kecocokan_pelanggan": 0.25, "daya_beli": 0.1,
        "persaingan": 0.2, "akses": 0.1, "penarik_keramaian": 0.1
    });

    assert_eq!(normalised(&weights), [25, 25, 10, 20, 10, 10]);
}

#[test]
fn any_positive_scale_is_accepted_and_rounding_never_loses_a_point() {
    let thirds = normalised(&json!({"permintaan": 1, "daya_beli": 1, "akses": 1}));
    let sixths = normalised(&json!({
        "permintaan": 7, "kecocokan_pelanggan": 7, "daya_beli": 7,
        "persaingan": 7, "akses": 7, "penarik_keramaian": 7
    }));
    let huge = normalised(&json!({"permintaan": 900_000, "persaingan": 100_000}));

    assert_eq!(thirds.iter().sum::<u32>(), 100);
    assert_eq!(sixths.iter().sum::<u32>(), 100);
    assert_eq!(huge, [90, 0, 0, 10, 0, 0]);
}

#[test]
fn nonsense_weights_are_refused() {
    for bad in [
        json!({}),
        json!({"permintaan": 0}),
        json!({"permintaan": -1, "akses": 2}),
        json!({"permintaan": "banyak"}),
        json!({"permintaan": 1e12}),
        json!({"tidak_ada": 5}),
        json!([1, 2, 3]),
        json!(5),
    ] {
        assert!(
            matches!(normalise(&bad), Err(ToolError::InvalidArguments(_))),
            "{bad}"
        );
    }
}

#[test]
fn there_is_one_indonesian_name_for_every_factor() {
    for key in FactorKey::ALL {
        assert_eq!(
            WEIGHT_NAMES
                .iter()
                .filter(|(_, named)| *named == key)
                .count(),
            1
        );
    }
}
