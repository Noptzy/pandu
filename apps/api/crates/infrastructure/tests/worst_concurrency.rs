#![cfg(feature = "integration")]

#[path = "common/seeded.rs"]
mod seeded;

use std::time::Duration;

use chrono::{DateTime, Utc};
use fred::prelude::{Client, ClientLike, Config};
use pandu_application::auth::AuthenticatedOwner;
use pandu_domain::area::Profile;
use pandu_domain::menu::{MenuRepository, MenuWriteError};
use pandu_domain::ports::{ImportStore, PendingImport};
use pandu_domain::user::UserRepository;
use pandu_domain::watchlist::{Insertion, SavedBy, WatchlistItem, WatchlistRepository};
use pandu_infrastructure::cache::ValkeyImportStore;
use pandu_infrastructure::db::repository::{
    SeaOrmMenuRepository, SeaOrmUserRepository, SeaOrmWatchlistRepository,
};
use pandu_testkit::kitchen_world::sample_menu;
use pandu_testkit::{TestPostgres, sample_account, start_valkey};
use seeded::seeded_postgres;
use tokio::task::JoinSet;
use uuid::Uuid;

const RIVALS: u128 = 20;

async fn register(postgres: &TestPostgres) -> AuthenticatedOwner {
    let account = sample_account("rani@kopi.id", "Kopi Senja");
    SeaOrmUserRepository::new(postgres.connection.clone())
        .register(&account)
        .await
        .expect("the account is registered");
    AuthenticatedOwner {
        user_id: account.user.id(),
        business_id: account.business.id(),
    }
}

fn moment(seconds: i64) -> DateTime<Utc> {
    DateTime::from_timestamp(1_797_000_000 + seconds, 0).expect("a valid time")
}

#[tokio::test]
async fn twenty_rivals_saving_the_same_menu_name_create_exactly_one() {
    let postgres = seeded_postgres().await;
    let owner = register(&postgres).await;
    let repository = SeaOrmMenuRepository::new(postgres.connection.clone());
    let mut rivals = JoinSet::new();
    for number in 1..=RIVALS {
        let repository = repository.clone();
        let item = sample_menu(owner.business_id, number, "Latte");
        rivals.spawn(async move { repository.insert(&item).await });
    }

    let outcomes = rivals.join_all().await;

    assert_eq!(outcomes.iter().filter(|o| o.is_ok()).count(), 1);
    assert!(
        outcomes
            .iter()
            .all(|o| matches!(o, Ok(()) | Err(MenuWriteError::NameTaken)))
    );
    assert_eq!(repository.list(owner.business_id).await.unwrap().len(), 1);
}

#[tokio::test]
async fn twenty_rivals_saving_the_same_area_keep_one_entry() {
    let postgres = seeded_postgres().await;
    let owner = register(&postgres).await;
    let repository = SeaOrmWatchlistRepository::new(postgres.connection.clone());
    let mut rivals = JoinSet::new();
    for _ in 0..RIVALS {
        let repository = repository.clone();
        let item = WatchlistItem {
            id: Uuid::new_v4(),
            business_id: owner.business_id,
            area_id: 3,
            profile: Profile::Coffee,
            note: None,
            saved_by: SavedBy::Owner,
            saved_by_user: owner.user_id,
            created_at: moment(0),
        };
        rivals.spawn(async move { repository.insert(&item).await });
    }

    let outcomes = rivals.join_all().await;

    let saved = outcomes
        .iter()
        .filter(|o| matches!(o, Ok(Insertion::Saved { .. })))
        .count();
    assert_eq!(saved, 1);
    assert!(outcomes.iter().all(Result::is_ok));
    assert_eq!(repository.list(owner.business_id).await.unwrap().len(), 1);
}

#[tokio::test]
async fn twenty_rivals_taking_one_import_preview_get_it_exactly_once() {
    let valkey = start_valkey().await.expect("valkey container starts");
    let config = Config::from_url(&valkey.url).expect("a valid url");
    let client = Client::new(config, None, None, None);
    client.init().await.expect("client connects");
    let store = ValkeyImportStore::new(client);
    let business = Uuid::from_u128(1);
    let pending = PendingImport {
        rows: Vec::new(),
        expires_at: moment(900),
    };
    let token = store
        .put(business, &pending, Duration::from_mins(15))
        .await
        .unwrap();
    let mut rivals = JoinSet::new();
    for _ in 0..RIVALS {
        let (store, token) = (store.clone(), token.clone());
        rivals.spawn(async move { store.take(business, &token).await });
    }

    let outcomes = rivals.join_all().await;

    let winners = outcomes.iter().filter(|o| matches!(o, Ok(Some(_)))).count();
    assert_eq!(winners, 1);
}
