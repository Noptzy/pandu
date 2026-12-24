use pandu_domain::production::{CUSTOM_CHOICE, Preset, WeightSetting, Weights};

#[test]
fn a_business_that_chose_nothing_follows_the_best_sellers() {
    let setting = WeightSetting::default();

    assert_eq!(setting.code(), "terlaris");
    assert_eq!(setting.weights(), Preset::BestSelling.weights());
}

#[test]
fn every_preset_keeps_its_own_code_and_weights() {
    for preset in Preset::ALL {
        let setting = WeightSetting::Preset(preset);

        assert_eq!(setting.code(), preset.as_str());
        assert_eq!(setting.weights(), preset.weights());
    }
}

#[test]
fn own_weights_stay_custom_even_when_they_equal_a_preset() {
    let same = Weights::new([35, 15, 20, 15, 5, 10]).unwrap();

    let setting = WeightSetting::Custom(same);

    assert_eq!(setting.code(), CUSTOM_CHOICE);
    assert_eq!(setting.weights(), same);
}
