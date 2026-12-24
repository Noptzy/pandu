#![cfg(feature = "integration")]

#[path = "common/decided.rs"]
mod decided;
#[path = "common/seeded.rs"]
mod seeded;

use decided::{moment, record, register};
use pandu_domain::area::Profile;
use pandu_domain::watchlist::{
    Insertion, SavedBy, WatchlistItem, WatchlistNote, WatchlistRepository, WatchlistWriter,
};
use pandu_infrastructure::db::business_scope::enter_business;
use pandu_infrastructure::db::repository::SeaOrmWatchlistRepository;
use sea_orm::TransactionTrait;
use seeded::seeded_postgres;
use uuid::Uuid;

fn item(business_id: Uuid, user_id: Uuid, area_id: i16) -> WatchlistItem {
    WatchlistItem {
        id: Uuid::new_v4(),
        business_id,
        area_id,
        profile: Profile::Coffee,
        note: WatchlistNote::parse("Dekat kampus").unwrap(),
        saved_by: SavedBy::Owner,
        saved_by_user: user_id,
        created_at: moment(i64::from(area_id)),
    }
}

#[tokio::test]
async fn saves_lists_and_deletes_within_one_business() {
    let postgres = seeded_postgres().await;
    let watchlist = SeaOrmWatchlistRepository::new(postgres.connection.clone());
    let owner = register(&postgres.connection, "rani@kopi.id").await;
    let first = item(owner.business_id, owner.user_id, 1);
    let second = item(owner.business_id, owner.user_id, 2);
    let stranger = record(Uuid::new_v4(), moment(0)).approval.business_id();

    let saved = watchlist.insert(&first).await.unwrap();
    watchlist.insert(&second).await.unwrap();
    let duplicate = watchlist
        .insert(&item(owner.business_id, owner.user_id, 1))
        .await
        .unwrap();
    let listed = watchlist.list(owner.business_id).await.unwrap();
    let foreign = watchlist.delete(stranger, first.id).await.unwrap();
    let removed = watchlist.delete(owner.business_id, first.id).await.unwrap();

    assert_eq!(
        saved,
        Insertion::Saved {
            saved_by_name: "Rani Lestari".to_owned()
        }
    );
    assert_eq!(duplicate, Insertion::Duplicate);
    assert_eq!(listed.len(), 2);
    assert_eq!(listed[0].item, second);
    assert_eq!(listed[1].saved_by_name, "Rani Lestari");
    assert!(!foreign);
    assert!(removed);
}

#[tokio::test]
async fn a_write_inside_a_transaction_disappears_when_it_is_dropped() {
    let postgres = seeded_postgres().await;
    let watchlist = SeaOrmWatchlistRepository::new(postgres.connection.clone());
    let owner = register(&postgres.connection, "rani@kopi.id").await;
    let row = item(owner.business_id, owner.user_id, 3);

    let mut dropped = postgres.connection.begin().await.unwrap();
    enter_business(&dropped, owner.business_id).await.unwrap();
    watchlist.insert_within(&mut dropped, &row).await.unwrap();
    drop(dropped);
    let after_drop = watchlist.list(owner.business_id).await.unwrap();

    let mut kept = postgres.connection.begin().await.unwrap();
    enter_business(&kept, owner.business_id).await.unwrap();
    watchlist.insert_within(&mut kept, &row).await.unwrap();
    watchlist.insert_within(&mut kept, &row).await.unwrap();
    kept.commit().await.unwrap();
    let after_commit = watchlist.list(owner.business_id).await.unwrap();

    assert_eq!(after_drop.len(), 0);
    assert_eq!(after_commit.len(), 1);
}
