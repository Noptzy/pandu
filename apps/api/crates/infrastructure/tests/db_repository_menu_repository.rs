#![cfg(feature = "integration")]

#[path = "common/account.rs"]
mod account;
#[path = "common/stored_menu.rs"]
mod stored_menu;

use account::{postgres, register};
use pandu_domain::menu::MenuItem;
use pandu_domain::menu::{MenuRepository, MenuWriteError};
use pandu_domain::sales::{Sale, SaleRepository};
use pandu_infrastructure::db::repository::{SeaOrmMenuRepository, SeaOrmSaleRepository};
use pandu_testkit::kitchen_world::{moment, sample_menu, sample_sale};
use stored_menu::saved_menu;
use uuid::Uuid;

fn sale(item: &MenuItem, date: &str, quantity: u32, seconds: i64) -> Sale {
    Sale {
        created_at: moment(seconds),
        ..sample_sale(item, Uuid::new_v4().as_u128(), date, quantity)
    }
}

#[tokio::test]
async fn menus_are_scoped_to_their_business_and_sorted_by_name() {
    let postgres = postgres().await;
    let mine = register(&postgres, "rani@kopi.id").await;
    let theirs = register(&postgres, "budi@kopi.id").await;
    let latte = saved_menu(&postgres, mine, "Latte").await;
    let americano = saved_menu(&postgres, mine, "Americano").await;
    let foreign = saved_menu(&postgres, theirs, "Latte").await;
    let repository = SeaOrmMenuRepository::new(postgres.connection.clone());

    let listed = repository.list(mine).await.unwrap();

    assert_eq!(listed, [americano, latte.clone()]);
    assert_eq!(repository.find(mine, latte.id).await, Ok(Some(latte)));
    assert_eq!(repository.find(mine, foreign.id).await, Ok(None));
    assert_eq!(repository.delete(mine, foreign.id).await, Ok(false));
}

#[tokio::test]
async fn names_clash_without_minding_case_on_insert_and_update() {
    let postgres = postgres().await;
    let business = register(&postgres, "rani@kopi.id").await;
    saved_menu(&postgres, business, "Latte").await;
    let other = saved_menu(&postgres, business, "Mocha").await;
    let repository = SeaOrmMenuRepository::new(postgres.connection.clone());
    let mut renamed: MenuItem = other.clone();
    renamed.fields.name = "LATTE".to_owned();

    assert_eq!(
        repository.insert(&sample_menu(business, 77, "latte")).await,
        Err(MenuWriteError::NameTaken)
    );
    assert_eq!(
        repository.update(&renamed).await,
        Err(MenuWriteError::NameTaken)
    );
}

#[tokio::test]
async fn an_update_of_a_vanished_or_foreign_item_is_missing() {
    let postgres = postgres().await;
    let business = register(&postgres, "rani@kopi.id").await;
    let theirs = register(&postgres, "budi@kopi.id").await;
    let stored = saved_menu(&postgres, business, "Latte").await;
    let repository = SeaOrmMenuRepository::new(postgres.connection.clone());
    let mut foreign = stored.clone();
    foreign.business_id = theirs;
    let mut changed = stored.clone();
    changed.fields.stock = 0;

    assert_eq!(
        repository.update(&foreign).await,
        Err(MenuWriteError::Missing)
    );
    assert_eq!(repository.update(&changed).await, Ok(()));
    assert_eq!(
        repository.find(business, stored.id).await,
        Ok(Some(changed))
    );
}

#[tokio::test]
async fn deleting_a_menu_deletes_its_sales() {
    let postgres = postgres().await;
    let business = register(&postgres, "rani@kopi.id").await;
    let item = saved_menu(&postgres, business, "Latte").await;
    let sales = SeaOrmSaleRepository::new(postgres.connection.clone());
    sales
        .insert(&[sale(&item, "2026-12-17", 2, 0)])
        .await
        .unwrap();
    let repository = SeaOrmMenuRepository::new(postgres.connection.clone());

    assert_eq!(repository.delete(business, item.id).await, Ok(true));

    assert_eq!(sales.counts_by_menu_item(business).await, Ok(Vec::new()));
}
