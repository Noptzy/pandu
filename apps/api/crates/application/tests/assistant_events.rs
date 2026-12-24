use pandu_application::assistant::{MapEffect, MapMode};
use pandu_domain::area::Profile;
use pandu_domain::conversation::{AnswerMode, StepStatus};

#[test]
fn codes_match_the_stream_contract() {
    assert_eq!(StepStatus::Running.as_str(), "running");
    assert_eq!(StepStatus::Done.as_str(), "done");
    assert_eq!(StepStatus::Failed.as_str(), "failed");
    assert_eq!(MapMode::Coffee.as_str(), "kopi");
    assert_eq!(MapMode::Eatery.as_str(), "makan");
    assert_eq!(MapMode::Density.as_str(), "kepadatan");
    assert_eq!(AnswerMode::Model.as_str(), "model");
    assert_eq!(AnswerMode::Local.as_str(), "local");
}

#[test]
fn a_profile_picks_its_map_mode_and_an_empty_effect_changes_nothing() {
    let effect = MapEffect::default();

    assert_eq!(MapMode::for_profile(Profile::Coffee), MapMode::Coffee);
    assert_eq!(MapMode::for_profile(Profile::Eatery), MapMode::Eatery);
    assert_eq!(effect.mode, None);
    assert_eq!(effect.select, None);
    assert_eq!(effect.compare, [] as [i16; 0]);
}
