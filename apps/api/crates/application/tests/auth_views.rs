use std::collections::BTreeSet;

use pandu_application::auth::CurrentUser;
use pandu_domain::business::{BusinessStage, CustomerSegment, FnbType, PriceRange, WelcomeProfile};
use pandu_testkit::sample_account;

#[test]
fn shows_the_first_name_and_the_business_of_a_new_account() {
    let account = sample_account("Rani@Kopi.ID", "Kopi Senja");

    let current = CurrentUser::new(&account);

    assert_eq!(current.id, account.user.id());
    assert_eq!(current.name, "Rani Lestari");
    assert_eq!(current.first_name, "Rani");
    assert_eq!(current.email, "Rani@Kopi.ID");
    assert_eq!(current.business.id, account.business.id());
    assert_eq!(current.business.name, "Kopi Senja");
    assert!(!current.onboarded());
}

#[test]
fn onboarded_follows_the_welcome_answers() {
    let mut account = sample_account("rani@kopi.id", "Kopi Senja");
    account.business.update_profile(
        WelcomeProfile {
            stage: Some(BusinessStage::Planning),
            current_area: None,
            fnb_type: Some(FnbType::CoffeeShop),
            customers: Some(BTreeSet::from([CustomerSegment::Students])),
            price_range: Some(PriceRange::Mid),
        },
        account.business.updated_at(),
    );

    assert!(CurrentUser::new(&account).onboarded());
}

#[test]
fn a_half_answered_welcome_is_not_onboarded() {
    let mut account = sample_account("rani@kopi.id", "Kopi Senja");
    account.business.update_profile(
        WelcomeProfile {
            stage: Some(BusinessStage::Operating),
            ..WelcomeProfile::default()
        },
        account.business.updated_at(),
    );

    assert!(!CurrentUser::new(&account).onboarded());
}

#[test]
fn a_single_word_or_emoji_name_still_has_a_first_name() {
    let mut account = sample_account("rani@kopi.id", "Kopi Senja");
    account.user = pandu_domain::user::User::restore(
        account.user.id(),
        pandu_domain::user::PersonName::parse("Wulan 🌙").unwrap(),
        account.user.email().clone(),
        account.user.password_hash().clone(),
        account.user.created_at(),
        account.user.updated_at(),
    );

    assert_eq!(CurrentUser::new(&account).first_name, "Wulan");
}
