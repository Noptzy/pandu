use std::collections::BTreeSet;

use pandu_domain::business::{BusinessStage, CustomerSegment, FnbType, PriceRange, WelcomeProfile};

fn answered(stage: BusinessStage, current_area: Option<u16>) -> WelcomeProfile {
    WelcomeProfile {
        stage: Some(stage),
        current_area,
        fnb_type: Some(FnbType::Eatery),
        customers: Some(BTreeSet::from([CustomerSegment::Tourists])),
        price_range: Some(PriceRange::Budget),
    }
}

#[test]
fn only_planning_does_not_need_a_current_area() {
    assert!(!BusinessStage::Planning.needs_current_area());
    assert!(BusinessStage::Operating.needs_current_area());
    assert!(BusinessStage::Expanding.needs_current_area());
}

#[test]
fn a_default_profile_is_not_complete() {
    assert!(!WelcomeProfile::default().is_complete());
}

#[test]
fn planning_without_an_area_is_complete() {
    assert!(answered(BusinessStage::Planning, None).is_complete());
}

#[test]
fn planning_with_an_area_is_not_complete() {
    assert!(!answered(BusinessStage::Planning, Some(3)).is_complete());
}

#[test]
fn operating_and_expanding_need_an_area() {
    for stage in [BusinessStage::Operating, BusinessStage::Expanding] {
        assert!(
            answered(stage, Some(0)).is_complete(),
            "{stage:?} with area 0"
        );
        assert!(
            answered(stage, Some(29)).is_complete(),
            "{stage:?} with area 29"
        );
        assert!(
            !answered(stage, None).is_complete(),
            "{stage:?} without area"
        );
    }
}

#[test]
fn an_area_without_a_stage_is_not_complete() {
    let profile = WelcomeProfile {
        stage: None,
        ..answered(BusinessStage::Operating, Some(3))
    };
    assert!(!profile.is_complete());
}

#[test]
fn every_other_answer_is_still_required() {
    for stage in BusinessStage::ALL {
        let area = stage.needs_current_area().then_some(5);
        let complete = answered(*stage, area);
        assert!(complete.is_complete(), "{stage:?}");
        let without_type = WelcomeProfile {
            fnb_type: None,
            ..complete.clone()
        };
        let without_customers = WelcomeProfile {
            customers: None,
            ..complete.clone()
        };
        let without_price = WelcomeProfile {
            price_range: None,
            ..complete
        };
        for profile in [without_type, without_customers, without_price] {
            assert!(!profile.is_complete(), "{profile:?}");
        }
    }
}

#[test]
fn an_empty_customer_set_is_still_an_answer() {
    let profile = WelcomeProfile {
        customers: Some(BTreeSet::new()),
        ..answered(BusinessStage::Planning, None)
    };
    assert!(profile.is_complete());
}
