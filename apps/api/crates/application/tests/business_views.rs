use std::collections::BTreeSet;

use pandu_application::business::BusinessView;
use pandu_domain::business::{BusinessStage, CustomerSegment, FnbType, PriceRange, WelcomeProfile};
use pandu_testkit::sample_account;

#[test]
fn a_new_business_is_blank_and_not_onboarded() {
    let account = sample_account("rani@kopi.id", "Kopi Senja");

    let view = BusinessView::new(&account.business);

    assert_eq!(view.id, account.business.id());
    assert_eq!(view.name, "Kopi Senja");
    assert_eq!(view.stage, None);
    assert_eq!(view.area_id, None);
    assert_eq!(view.fnb_type, None);
    assert_eq!(view.customers, Vec::<CustomerSegment>::new());
    assert_eq!(view.price_range, None);
    assert!(!view.onboarded);
}

#[test]
fn a_complete_profile_is_shown_in_full_and_onboarded() {
    let mut account = sample_account("rani@kopi.id", "Kopi Senja");
    account.business.update_profile(
        WelcomeProfile {
            stage: Some(BusinessStage::Expanding),
            current_area: Some(7),
            fnb_type: Some(FnbType::Bakery),
            customers: Some(BTreeSet::from([
                CustomerSegment::Tourists,
                CustomerSegment::Students,
            ])),
            price_range: Some(PriceRange::Premium),
        },
        account.business.updated_at(),
    );

    let view = BusinessView::new(&account.business);

    assert_eq!(view.stage, Some(BusinessStage::Expanding));
    assert_eq!(view.area_id, Some(7));
    assert_eq!(view.fnb_type, Some(FnbType::Bakery));
    assert_eq!(
        view.customers,
        vec![CustomerSegment::Students, CustomerSegment::Tourists]
    );
    assert_eq!(view.price_range, Some(PriceRange::Premium));
    assert!(view.onboarded);
}
