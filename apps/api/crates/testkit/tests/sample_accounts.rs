use pandu_testkit::{FakePasswordHasher, SAMPLE_PASSWORD, sample_account};

#[test]
fn builds_a_user_with_a_business_it_owns_and_a_matching_hash() {
    let account = sample_account("Rani@Kopi.ID", "Kopi Senja");

    assert_eq!(account.user.email().as_str(), "Rani@Kopi.ID");
    assert_eq!(account.user.name().first_name(), "Rani");
    assert_eq!(account.business.owner_id(), account.user.id());
    assert_eq!(account.business.name().as_str(), "Kopi Senja");
    assert_eq!(
        account.user.password_hash(),
        &FakePasswordHasher::hash_of(SAMPLE_PASSWORD)
    );
    assert!(!account.business.has_completed_welcome());
}

#[test]
fn every_account_gets_fresh_ids() {
    let first = sample_account("a@kopi.id", "Kopi Satu");
    let second = sample_account("a@kopi.id", "Kopi Satu");

    assert_ne!(first.user.id(), second.user.id());
    assert_ne!(first.business.id(), second.business.id());
}
