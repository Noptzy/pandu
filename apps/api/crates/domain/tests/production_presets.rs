use pandu_domain::production::{Preset, UnknownPreset, Weights};

#[test]
fn the_three_presets_follow_the_prototype_order() {
    let keys: Vec<&str> = Preset::ALL.iter().map(|preset| preset.as_str()).collect();
    assert_eq!(keys, ["terlaris", "untung", "modal"]);
}

#[test]
fn labels_are_the_prototype_copy() {
    let labels: Vec<&str> = Preset::ALL.iter().map(|preset| preset.label()).collect();
    assert_eq!(
        labels,
        [
            "Fokus terlaris",
            "Fokus keuntungan",
            "Fokus efisiensi modal"
        ]
    );
}

#[test]
fn best_selling_weights_match_the_prototype() {
    assert_eq!(
        Preset::BestSelling.weights().percentages(),
        [35, 15, 20, 15, 5, 10]
    );
}

#[test]
fn profit_weights_match_the_prototype() {
    assert_eq!(
        Preset::Profit.weights().percentages(),
        [20, 35, 10, 10, 15, 10]
    );
}

#[test]
fn capital_efficiency_weights_match_the_prototype() {
    assert_eq!(
        Preset::CapitalEfficiency.weights().percentages(),
        [15, 15, 10, 25, 15, 20]
    );
}

#[test]
fn every_preset_totals_one_hundred_and_passes_validation() {
    for preset in Preset::ALL {
        let percentages = preset.weights().percentages();
        assert_eq!(percentages.iter().sum::<u32>(), 100, "{}", preset.as_str());
        let values = percentages.map(i64::from);
        assert_eq!(Weights::new(values), Ok(preset.weights()));
    }
}

#[test]
fn names_round_trip_for_every_preset() {
    for preset in Preset::ALL {
        assert_eq!(preset.as_str().parse::<Preset>(), Ok(preset));
    }
}

#[test]
fn unknown_names_are_rejected_with_the_given_text() {
    for name in [
        "",
        "Terlaris",
        " terlaris",
        "terlaris ",
        "kustom",
        "untung\n",
        "profit",
    ] {
        assert_eq!(
            name.parse::<Preset>(),
            Err(UnknownPreset(name.to_owned())),
            "{name:?}"
        );
    }
}

#[test]
fn error_message_quotes_the_unknown_name() {
    let error = "kustom".parse::<Preset>().expect_err("unknown");
    assert_eq!(error.to_string(), "pilihan bobot \"kustom\" tidak dikenal");
}
