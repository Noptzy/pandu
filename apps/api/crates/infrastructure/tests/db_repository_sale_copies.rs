#![cfg(feature = "integration")]

#[path = "common/account.rs"]
mod account;
#[path = "common/stored_menu.rs"]
mod stored_menu;

use std::time::Duration;

use account::{postgres, register};
use pandu_domain::menu::MenuItem;
use pandu_domain::sales::Sale;
use pandu_infrastructure::db::entities;
use pandu_infrastructure::db::repository::sale_copies::delete_extra_copies;
use pandu_infrastructure::db::repository::sale_writes::insert_sales;
use pandu_testkit::kitchen_world::sample_sale;
use sea_orm::{DatabaseConnection, EntityTrait, TransactionTrait};
use stored_menu::saved_menu;
use uuid::Uuid;

fn sale(item: &MenuItem) -> Sale {
    sample_sale(item, Uuid::new_v4().as_u128(), "2026-12-17", 1)
}

async fn left(db: &DatabaseConnection) -> Vec<Uuid> {
    let rows = entities::sale::Entity::find().all(db).await.unwrap();
    let mut ids: Vec<Uuid> = rows.iter().map(|row| row.id).collect();
    ids.sort_unstable();
    ids
}

#[tokio::test]
async fn only_wanted_extra_copies_go_and_never_the_last_row() {
    let postgres = postgres().await;
    let db = &postgres.admin;
    let business = register(&postgres, "rani@kopi.id").await;
    let theirs = register(&postgres, "budi@kopi.id").await;
    let item = saved_menu(&postgres, business, "Latte").await;
    let mut rows = [sale(&item), sale(&item), sale(&item)];
    rows.sort_by_key(|row| row.id);
    insert_sales(db, &rows).await.unwrap();
    let ids = rows.map(|row| row.id);

    delete_extra_copies(db, theirs, &ids).await.unwrap();
    delete_extra_copies(db, business, &[]).await.unwrap();
    assert_eq!(left(db).await, ids);
    let unit = db.begin().await.unwrap();
    delete_extra_copies(&unit, business, &ids).await.unwrap();
    unit.rollback().await.unwrap();
    assert_eq!(left(db).await, ids);
    delete_extra_copies(db, business, &[ids[0], ids[2]])
        .await
        .unwrap();

    assert_eq!(left(db).await, ids[..2]);
}

#[tokio::test]
async fn a_copy_stays_when_its_original_is_being_deleted_at_the_same_time() {
    let postgres = postgres().await;
    let db = postgres.admin.clone();
    let business = register(&postgres, "rani@kopi.id").await;
    let item = saved_menu(&postgres, business, "Latte").await;
    let mut rows = [sale(&item), sale(&item)];
    rows.sort_by_key(|row| row.id);
    insert_sales(&db, &rows).await.unwrap();
    let [original, copy] = rows.map(|row| row.id);
    let manual = db.begin().await.unwrap();
    entities::sale::Entity::delete_by_id(original)
        .exec(&manual)
        .await
        .unwrap();

    let removal = tokio::spawn({
        let db = db.clone();
        async move {
            let unit = db.begin().await.unwrap();
            delete_extra_copies(&unit, business, &[copy]).await.unwrap();
            unit.commit().await.unwrap();
        }
    });
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert!(!removal.is_finished());
    manual.commit().await.unwrap();
    removal.await.unwrap();

    assert_eq!(left(&db).await, [copy]);
}
