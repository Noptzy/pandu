use pandu_domain::StorageError;
use pandu_domain::business::WelcomeProfile;
use pandu_domain::business::{BusinessRepository, BusinessWriteError};
use pandu_domain::user::{Email, RegisterError, UserRepository};
use pandu_testkit::{FakeUserStore, sample_account};
use uuid::Uuid;

#[tokio::test]
async fn registers_an_account_and_finds_it_by_email_and_id() {
    let store = FakeUserStore::default();
    let account = sample_account("Rani@Kopi.ID", "Kopi Senja");

    store.register(&account).await.unwrap();

    let email = Email::parse("rani@kopi.id").unwrap();
    assert_eq!(
        store.find_by_email(&email).await.unwrap(),
        Some(account.clone())
    );
    assert_eq!(
        store.find_by_id(account.user.id()).await.unwrap(),
        Some(account.clone())
    );
    assert_eq!(store.find_by_id(Uuid::new_v4()).await.unwrap(), None);
    assert_eq!(
        store.find_by_owner(account.user.id()).await.unwrap(),
        Some(account.business)
    );
}

#[tokio::test]
async fn refuses_a_second_account_with_the_same_email_in_any_case() {
    let store = FakeUserStore::default().with_account(sample_account("rani@kopi.id", "A B"));

    let result = store.register(&sample_account("RANI@kopi.ID", "C D")).await;

    assert_eq!(result, Err(RegisterError::EmailTaken));
    assert_eq!(store.accounts().len(), 1);
    assert_eq!(store.register_calls(), 1);
}

#[tokio::test]
async fn an_injected_register_failure_fires_once_and_stores_nothing() {
    let store = FakeUserStore::default();
    store.fail_next_register_with(RegisterError::Storage(StorageError::Unavailable));

    let first = store.register(&sample_account("rani@kopi.id", "A B")).await;
    let second = store.register(&sample_account("rani@kopi.id", "A B")).await;

    assert!(first.is_err());
    assert!(second.is_ok());
    assert_eq!(store.accounts().len(), 1);
}

#[tokio::test]
async fn an_injected_read_failure_fires_once() {
    let account = sample_account("rani@kopi.id", "A B");
    let store = FakeUserStore::default().with_account(account.clone());
    store.fail_next_read_with(StorageError::Unavailable);

    assert!(store.find_by_id(account.user.id()).await.is_err());
    assert!(store.find_by_id(account.user.id()).await.is_ok());
}

#[tokio::test]
async fn updating_replaces_the_stored_business() {
    let account = sample_account("rani@kopi.id", "Kopi Senja");
    let store = FakeUserStore::default().with_account(account.clone());
    let mut renamed = account.business.clone();
    renamed.rename(
        pandu_domain::business::BusinessName::parse("Nama Baru").unwrap(),
        account.business.updated_at(),
    );

    store.update(&renamed).await.unwrap();

    assert_eq!(store.accounts()[0].business, renamed);
}

#[tokio::test]
async fn updating_an_unknown_business_or_area_is_refused() {
    let account = sample_account("rani@kopi.id", "Kopi Senja");
    let stranger = sample_account("budi@warung.id", "Warung Budi");
    let store = FakeUserStore::default()
        .with_account(account.clone())
        .with_known_areas(vec![1, 2]);
    let mut in_unknown_area = account.business.clone();
    in_unknown_area.update_profile(
        WelcomeProfile {
            current_area: Some(3),
            ..WelcomeProfile::default()
        },
        account.business.updated_at(),
    );

    assert_eq!(
        store.update(&stranger.business).await,
        Err(BusinessWriteError::Missing)
    );
    assert_eq!(
        store.update(&in_unknown_area).await,
        Err(BusinessWriteError::UnknownArea)
    );
    store.fail_next_update_with(BusinessWriteError::Storage(StorageError::Unavailable));
    assert!(store.update(&account.business).await.is_err());
    assert!(store.update(&account.business).await.is_ok());
}

#[tokio::test]
async fn deleting_a_business_removes_its_account_only_and_can_fail_on_demand() {
    let mine = sample_account("rani@kopi.id", "Kopi Senja");
    let theirs = sample_account("budi@warung.id", "Warung Budi");
    let store = FakeUserStore::default()
        .with_account(mine.clone())
        .with_account(theirs.clone());

    store.fail_next_delete_with(BusinessWriteError::Storage(StorageError::Unavailable));
    assert!(store.delete_with_account(&mine.business).await.is_err());
    assert_eq!(store.accounts().len(), 2);
    assert!(store.delete_with_account(&mine.business).await.is_ok());
    assert_eq!(store.accounts(), vec![theirs]);
    assert_eq!(
        store.delete_with_account(&mine.business).await,
        Err(BusinessWriteError::Missing)
    );
}

#[test]
fn a_new_password_hash_replaces_the_old_one_for_that_user_only() {
    use pandu_testkit::FakePasswordHasher;

    let mine = sample_account("rani@kopi.id", "Kopi Senja");
    let theirs = sample_account("budi@warung.id", "Warung Budi");
    let store = FakeUserStore::default()
        .with_account(mine.clone())
        .with_account(theirs.clone());
    let hash = FakePasswordHasher::hash_of("yang-baru-sekali");

    store.set_password_hash(mine.user.id(), &hash, mine.user.updated_at());
    store.set_password_hash(Uuid::new_v4(), &hash, mine.user.updated_at());

    assert_eq!(*store.accounts()[0].user.password_hash(), hash);
    assert_eq!(store.accounts()[1], theirs);
}
