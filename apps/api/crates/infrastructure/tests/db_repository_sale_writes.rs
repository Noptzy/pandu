#![cfg(feature = "integration")]

#[path = "common/account.rs"]
mod account;
#[path = "common/stored_menu.rs"]
mod stored_menu;

use account::{postgres, register};
use pandu_domain::menu::MenuItem;
use pandu_domain::sales::{Sale, SaleWriteError};
use pandu_infrastructure::db::entities;
use pandu_infrastructure::db::repository::sale_writes::{BATCH_SIZE, delete_sales, insert_sales};
use pandu_testkit::kitchen_world::sample_sale;
use sea_orm::{EntityTrait, PaginatorTrait};
use stored_menu::saved_menu;
use uuid::Uuid;

fn sale(item: &MenuItem) -> Sale {
    sample_sale(item, Uuid::new_v4().as_u128(), "2026-12-17", 1)
}

#[tokio::test]
async fn many_rows_are_written_in_batches_and_removed_by_id() {
    let postgres = postgres().await;
    let business = register(&postgres, "rani@kopi.id").await;
    let item = saved_menu(&postgres, business, "Latte").await;
    let rows: Vec<Sale> = (0..=BATCH_SIZE).map(|_| sale(&item)).collect();
    let ids: Vec<_> = rows.iter().map(|row| row.id).collect();

    insert_sales(&postgres.connection, &rows).await.unwrap();
    let removed = delete_sales(&postgres.connection, business, &ids).await;

    assert_eq!(removed, Ok(u64::try_from(BATCH_SIZE).unwrap() + 1));
}

#[tokio::test]
async fn one_bad_row_in_a_late_batch_stores_nothing() {
    let postgres = postgres().await;
    let business = register(&postgres, "rani@kopi.id").await;
    let theirs = register(&postgres, "budi@kopi.id").await;
    let item = saved_menu(&postgres, business, "Latte").await;
    let foreign = saved_menu(&postgres, theirs, "Latte").await;
    let mut rows: Vec<Sale> = (0..=BATCH_SIZE).map(|_| sale(&item)).collect();
    let mut stolen = sale(&item);
    stolen.facts.menu_item_id = foreign.id;
    rows.push(stolen);

    let found = insert_sales(&postgres.connection, &rows).await;

    assert_eq!(found, Err(SaleWriteError::UnknownMenuItem));
    let stored = entities::sale::Entity::find()
        .count(&postgres.admin)
        .await
        .unwrap();
    assert_eq!(stored, 0);
}

#[tokio::test]
async fn another_business_cannot_remove_these_rows() {
    let postgres = postgres().await;
    let business = register(&postgres, "rani@kopi.id").await;
    let theirs = register(&postgres, "budi@kopi.id").await;
    let item = saved_menu(&postgres, business, "Latte").await;
    let row = sale(&item);
    insert_sales(&postgres.connection, &[row]).await.unwrap();

    let removed = delete_sales(&postgres.connection, theirs, &[row.id]).await;

    assert_eq!(removed, Ok(0));
}
