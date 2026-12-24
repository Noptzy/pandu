use chrono::{TimeZone, Utc};
use pandu_domain::area::Profile;
use pandu_domain::watchlist::{SavedBy, WatchlistItem, WatchlistNote};
use uuid::Uuid;

fn item() -> WatchlistItem {
    WatchlistItem {
        id: Uuid::from_u128(1),
        business_id: Uuid::from_u128(2),
        area_id: 12,
        profile: Profile::Coffee,
        note: WatchlistNote::parse("Dekat kampus").unwrap(),
        saved_by: SavedBy::Owner,
        saved_by_user: Uuid::from_u128(3),
        created_at: Utc.with_ymd_and_hms(2026, 12, 18, 9, 0, 0).unwrap(),
    }
}

#[test]
fn a_copy_is_equal_to_the_item_it_came_from() {
    assert_eq!(item().clone(), item());
}

#[test]
fn the_same_area_for_another_profile_is_a_different_item() {
    let eatery = WatchlistItem {
        profile: Profile::Eatery,
        ..item()
    };

    assert_ne!(eatery, item());
}
