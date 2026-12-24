use std::collections::BTreeSet;

use chrono::{DateTime, Duration, TimeZone, Utc};
use pandu_domain::business::{
    Business, BusinessName, BusinessStage, CustomerSegment, FnbType, PriceRange, WelcomeProfile,
};
use uuid::Uuid;

fn moment() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 18, 9, 30, 0)
        .single()
        .expect("valid instant")
}

fn name(text: &str) -> BusinessName {
    BusinessName::parse(text).expect("valid name")
}

fn new_business() -> Business {
    Business::create(
        Uuid::from_u128(10),
        Uuid::from_u128(1),
        name("Kopi Senja"),
        moment(),
    )
}

fn answered_profile() -> WelcomeProfile {
    WelcomeProfile {
        stage: Some(BusinessStage::Operating),
        current_area: Some(7),
        fnb_type: Some(FnbType::CoffeeShop),
        customers: Some(BTreeSet::from([
            CustomerSegment::Students,
            CustomerSegment::Families,
        ])),
        price_range: Some(PriceRange::Mid),
    }
}

#[test]
fn creating_starts_with_an_unanswered_profile() {
    let business = new_business();
    assert_eq!(business.profile(), &WelcomeProfile::default());
    assert_eq!(business.profile().stage, None);
    assert_eq!(business.profile().current_area, None);
    assert_eq!(business.profile().fnb_type, None);
    assert_eq!(business.profile().customers, None);
    assert_eq!(business.profile().price_range, None);
    assert!(!business.has_completed_welcome());
}

#[test]
fn creating_sets_both_timestamps_and_keeps_ids() {
    let business = new_business();
    assert_eq!(business.id(), Uuid::from_u128(10));
    assert_eq!(business.owner_id(), Uuid::from_u128(1));
    assert_eq!(business.name().as_str(), "Kopi Senja");
    assert_eq!(business.created_at(), moment());
    assert_eq!(business.updated_at(), moment());
}

#[test]
fn restoring_keeps_profile_and_distinct_timestamps() {
    let later = moment() + Duration::days(5);
    let business = Business::restore(
        Uuid::from_u128(11),
        Uuid::from_u128(2),
        name("Warung Ratna"),
        answered_profile(),
        moment(),
        later,
    );
    assert_eq!(business.profile(), &answered_profile());
    assert_eq!(business.created_at(), moment());
    assert_eq!(business.updated_at(), later);
    assert!(business.has_completed_welcome());
}

#[test]
fn updating_the_profile_completes_the_welcome_and_touches_updated_at_only() {
    let mut business = new_business();
    let later = moment() + Duration::minutes(3);
    business.update_profile(answered_profile(), later);
    assert!(business.has_completed_welcome());
    assert_eq!(business.profile(), &answered_profile());
    assert_eq!(business.updated_at(), later);
    assert_eq!(business.created_at(), moment());
    assert_eq!(business.name().as_str(), "Kopi Senja");
}

#[test]
fn an_empty_customer_set_still_counts_as_answered() {
    let mut business = new_business();
    let profile = WelcomeProfile {
        customers: Some(BTreeSet::new()),
        ..answered_profile()
    };
    business.update_profile(profile, moment());
    assert!(business.has_completed_welcome());
}

#[test]
fn a_partly_answered_profile_is_not_complete() {
    let without_stage = WelcomeProfile {
        stage: None,
        ..answered_profile()
    };
    let without_type = WelcomeProfile {
        fnb_type: None,
        ..answered_profile()
    };
    let without_customers = WelcomeProfile {
        customers: None,
        ..answered_profile()
    };
    let without_price = WelcomeProfile {
        price_range: None,
        ..answered_profile()
    };
    for profile in [
        without_stage,
        without_type,
        without_customers,
        without_price,
    ] {
        assert!(!profile.is_complete(), "{profile:?}");
    }
}

#[test]
fn updating_with_an_empty_profile_reopens_the_welcome() {
    let mut business = new_business();
    business.update_profile(answered_profile(), moment());
    business.update_profile(WelcomeProfile::default(), moment() + Duration::hours(1));
    assert!(!business.has_completed_welcome());
}

#[test]
fn renaming_changes_the_name_and_touches_updated_at_only() {
    let mut business = new_business();
    business.update_profile(answered_profile(), moment());
    let later = moment() + Duration::days(1);
    business.rename(name("Kopi Fajar"), later);
    assert_eq!(business.name().as_str(), "Kopi Fajar");
    assert_eq!(business.updated_at(), later);
    assert_eq!(business.created_at(), moment());
    assert_eq!(business.profile(), &answered_profile());
    assert_eq!(business.owner_id(), Uuid::from_u128(1));
}

#[test]
fn customer_selection_ignores_duplicates_and_order() {
    let first: BTreeSet<CustomerSegment> = [
        CustomerSegment::Tourists,
        CustomerSegment::Students,
        CustomerSegment::Tourists,
    ]
    .into_iter()
    .collect();
    let second: BTreeSet<CustomerSegment> = [CustomerSegment::Students, CustomerSegment::Tourists]
        .into_iter()
        .collect();
    assert_eq!(first, second);
    assert_eq!(first.len(), 2);
}

#[test]
fn businesses_with_different_owners_are_different() {
    let first = Business::create(
        Uuid::from_u128(10),
        Uuid::from_u128(1),
        name("Kopi Senja"),
        moment(),
    );
    let second = Business::create(
        Uuid::from_u128(10),
        Uuid::from_u128(2),
        name("Kopi Senja"),
        moment(),
    );
    assert_ne!(first, second);
}
