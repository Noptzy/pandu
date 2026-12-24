use pandu_domain::StorageError;
use pandu_domain::area::Profile;
use pandu_domain::watchlist::{
    Insertion, SavedBy, WatchlistItem, WatchlistRepository, WatchlistWriter,
};
use pandu_testkit::{FakeUnit, FakeWatchlistStore};
use uuid::Uuid;

const BUSINESS: Uuid = Uuid::from_u128(10);
const USER: Uuid = Uuid::from_u128(1);

fn item(area_id: i16) -> WatchlistItem {
    WatchlistItem {
        id: Uuid::new_v4(),
        business_id: BUSINESS,
        area_id,
        profile: Profile::Coffee,
        note: None,
        saved_by: SavedBy::Owner,
        saved_by_user: USER,
        created_at: chrono::DateTime::from_timestamp(1_797_000_000, 0).unwrap(),
    }
}

#[tokio::test]
async fn one_spot_is_kept_once_and_names_fall_back() {
    let store = FakeWatchlistStore::default();

    let first = store.insert(&item(1)).await.unwrap();
    let second = store.insert(&item(1)).await.unwrap();

    assert_eq!(
        first,
        Insertion::Saved {
            saved_by_name: "Pemilik".to_owned()
        }
    );
    assert_eq!(second, Insertion::Duplicate);
    assert_eq!(store.items().len(), 1);
}

#[tokio::test]
async fn only_the_owning_business_lists_and_deletes() {
    let store = FakeWatchlistStore::default().named(USER, "Rani");
    let saved = item(2);
    store.seed(saved.clone());

    let theirs = store.list(Uuid::nil()).await.unwrap();
    let foreign = store.delete(Uuid::nil(), saved.id).await.unwrap();
    let mine = store.list(BUSINESS).await.unwrap();

    assert_eq!(theirs.len(), 0);
    assert!(!foreign);
    assert_eq!(mine[0].saved_by_name, "Rani");
    assert!(store.delete(BUSINESS, saved.id).await.unwrap());
}

#[tokio::test]
async fn a_write_in_a_unit_waits_for_the_commit_and_failures_are_one_shot() {
    let store = FakeWatchlistStore::default();
    let mut unit = FakeUnit::default();

    store.insert_within(&mut unit, &item(3)).await.unwrap();
    assert_eq!(store.items().len(), 0);
    unit.commit();
    assert_eq!(store.items().len(), 1);

    store.fail_next_with(StorageError::Unavailable);
    assert_eq!(store.list(BUSINESS).await, Err(StorageError::Unavailable));
    assert!(store.list(BUSINESS).await.is_ok());
}
