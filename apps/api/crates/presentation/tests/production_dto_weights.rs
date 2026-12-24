use pandu_application::production::WeightsInput;
use pandu_domain::production::{Preset, WeightSetting};
use pandu_presentation::production::dto::{SetWeightsRequest, WeightsResponse};
use serde_json::json;

#[test]
fn own_weights_arrive_in_criterion_order_with_gaps_kept() {
    let request: SetWeightsRequest =
        serde_json::from_value(json!({"weights": {"basi": 6, "jual": 1}})).unwrap();

    assert_eq!(
        WeightsInput::from(request),
        WeightsInput {
            preset: None,
            weights: Some([Some(1), None, None, None, None, Some(6)]),
        }
    );
}

#[test]
fn a_setting_is_written_with_its_code_and_six_shares() {
    let setting = WeightSetting::Preset(Preset::Profit);

    let value = serde_json::to_value(WeightsResponse::from(&setting)).unwrap();

    assert_eq!(value["preset"], "untung");
    assert_eq!(value["weights"].as_object().unwrap().len(), 6);
    let total: i64 = value["weights"]
        .as_object()
        .unwrap()
        .values()
        .map(|share| share.as_i64().unwrap())
        .sum();
    assert_eq!(total, 100);
}
