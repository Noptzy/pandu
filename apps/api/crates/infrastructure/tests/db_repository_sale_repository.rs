#![cfg(feature = "integration")]

#[path = "common/account.rs"]
mod account;
#[path = "common/stored_menu.rs"]
mod stored_menu;

use account::{postgres, register};
use pandu_domain::menu::MenuItem;
use pandu_domain::sales::{REDUNDANT_ROW_LIMIT, Sale, SaleRange, SaleRepository};
use pandu_infrastructure::db::repository::SeaOrmSaleRepository;
use pandu_testkit::TestPostgres;
use pandu_testkit::kitchen_world::{day, moment, sample_sale};
use stored_menu::saved_menu;
use uuid::Uuid;

fn sale(item: &MenuItem, date: &str, quantity: u32, seconds: i64) -> Sale {
    Sale {
        created_at: moment(seconds),
        ..sample_sale(item, Uuid::new_v4().as_u128(), date, quantity)
    }
}

async fn seeded() -> (TestPostgres, SeaOrmSaleRepository, MenuItem, MenuItem) {
    let postgres = postgres().await;
    let mine = register(&postgres, "rani@kopi.id").await;
    let theirs = register(&postgres, "budi@kopi.id").await;
    let latte = saved_menu(&postgres, mine, "Latte").await;
    let foreign = saved_menu(&postgres, theirs, "Latte").await;
    let repository = SeaOrmSaleRepository::new(postgres.connection.clone());
    repository
        .insert(&[
            sale(&latte, "2026-12-15", 1, 0),
            sale(&latte, "2026-12-17", 2, 1),
            sale(&latte, "2026-12-17", 2, 2),
            sale(&latte, "2026-12-17", 3, 3),
            sale(&latte, "2026-12-17", 2, 4),
        ])
        .await
        .unwrap();
    repository
        .insert(&[sale(&foreign, "2026-12-17", 2, 5)])
        .await
        .unwrap();
    (postgres, repository, latte, foreign)
}

fn range(from: &str, to: &str) -> SaleRange {
    SaleRange {
        from: day(from),
        to: day(to),
    }
}

#[tokio::test]
async fn pages_are_newest_first_scoped_and_named() {
    let (_postgres, repository, latte, _) = seeded().await;
    let all = range("2000-01-01", "2026-12-31");

    let first = repository.page(latte.business_id, all, 0, 2).await.unwrap();
    let last = repository.page(latte.business_id, all, 4, 2).await.unwrap();

    let seconds: Vec<i64> = first
        .iter()
        .chain(&last)
        .map(|record| (record.sale.created_at - moment(0)).num_seconds())
        .collect();
    assert_eq!(seconds, [4, 3, 0]);
    assert_eq!(first[0].product_name, "Latte");
    assert_eq!(repository.count(latte.business_id, all, 100).await, Ok(5));
    assert_eq!(repository.count(latte.business_id, all, 3).await, Ok(3));
    assert_eq!(
        repository
            .count(latte.business_id, range("2026-12-15", "2026-12-16"), 100)
            .await,
        Ok(1)
    );
}

#[tokio::test]
async fn extra_copies_are_every_identical_row_but_the_oldest() {
    let (_postgres, repository, latte, _) = seeded().await;

    let copies = repository.redundant(latte.business_id).await.unwrap();

    let seconds: Vec<i64> = copies
        .iter()
        .map(|record| (record.sale.created_at - moment(0)).num_seconds())
        .collect();
    assert_eq!(seconds, [2, 4]);
}

#[tokio::test]
async fn summaries_count_units_rows_and_facts_for_one_business() {
    let (_postgres, repository, latte, _) = seeded().await;

    let daily = repository
        .daily_units(latte.business_id, day("2026-12-16"), day("2026-12-17"))
        .await
        .unwrap();
    let facts = repository
        .facts_between(latte.business_id, range("2026-12-15", "2026-12-15"))
        .await
        .unwrap();
    let counts = repository
        .counts_by_menu_item(latte.business_id)
        .await
        .unwrap();

    assert_eq!(daily.len(), 1);
    assert_eq!((daily[0].units, daily[0].rows), (9, 4));
    assert_eq!(facts.len(), 1);
    assert_eq!(counts, [(latte.id, 5)]);
}

#[tokio::test]
async fn the_extra_copy_query_stops_at_its_row_limit() {
    let (_postgres, repository, latte, _) = seeded().await;
    let many: Vec<Sale> = (0..=REDUNDANT_ROW_LIMIT)
        .map(|_| sale(&latte, "2026-12-10", 1, 9))
        .collect();
    repository.insert(&many).await.unwrap();

    let copies = repository.redundant(latte.business_id).await.unwrap();

    assert_eq!(u64::try_from(copies.len()), Ok(REDUNDANT_ROW_LIMIT));
}
