#![cfg(feature = "integration")]

#[path = "common/config.rs"]
mod config;

use config::config;
use pandu_api::adapters::Adapters;
use pandu_api::use_case_wiring::use_cases;
use pandu_application::UseCases;
use pandu_application::auth::AuthenticatedOwner;
use pandu_application::sales::{SaleInput, SaleListInput};
use pandu_domain::approval::{ApprovalAction, ApprovalStatus};
use pandu_domain::menu::MenuInput;
use pandu_domain::user::UserRepository;
use pandu_testkit::{TestPostgres, TestValkey, sample_account, start_postgres, start_valkey};
use uuid::Uuid;

async fn wired() -> (UseCases, AuthenticatedOwner, TestPostgres, TestValkey) {
    let postgres = start_postgres().await.expect("postgres starts");
    let valkey = start_valkey().await.expect("valkey starts");
    let adapters = Adapters::connect(&config(&postgres.url, &valkey.url))
        .await
        .expect("connects");
    let account = sample_account("rani@kopi.id", "Kopi Senja");
    adapters.users.register(&account).await.unwrap();
    let owner = AuthenticatedOwner {
        user_id: account.user.id(),
        business_id: account.business.id(),
    };
    let services = use_cases(&adapters);
    (services, owner, postgres, valkey)
}

#[tokio::test]
async fn a_file_is_imported_and_what_was_sold_is_ranked() {
    let (services, owner, _postgres, _valkey) = wired().await;
    let menu = MenuInput {
        name: Some("Cappuccino".to_owned()),
        price: Some(24_000),
        cost: Some(8_000),
        stock: Some(0),
        shelf_life_days: Some(1),
        ..MenuInput::default()
    };
    let created = services.menu.create(&owner, menu).await.unwrap();
    let csv =
        "dGFuZ2dhbCxwcm9kdWssanVtbGFoLHBlbmRhcGF0YW4KMjAyNi0wMS0wNSxDYXBwdWNjaW5vLDMsNzIwMDAK";

    let preview = services
        .sales
        .preview(&owner, "jual.csv".to_owned(), csv.to_owned())
        .await
        .unwrap();
    let imported = services.sales.commit(&owner, preview.token).await.unwrap();
    let manual = SaleInput {
        date: Some("2026-01-05".to_owned()),
        menu_item_id: Some(created.item.id.to_string()),
        quantity: Some(3),
        revenue: Some(72_000),
    };
    services.sales.create(&owner, manual).await.unwrap();
    let duplicates = services.sales.duplicates(&owner).await.unwrap();
    let listed = services
        .sales
        .list(&owner, SaleListInput::default())
        .await
        .unwrap();
    let priority = services.production.priority(&owner).await.unwrap();

    assert_eq!(imported, 1);
    assert_eq!(duplicates.count, 1);
    assert_eq!(listed.info.total_items, 2);
    assert_eq!(priority.items.len(), 1);
}

#[tokio::test]
async fn requests_are_stored_and_run_once_approved() {
    let (services, owner, _postgres, _valkey) = wired().await;
    let action = ApprovalAction::DeleteDuplicateSales {
        sale_ids: vec![Uuid::from_u128(1)],
    };

    let requested = services.approvals.request(&owner, action).await.unwrap();
    let approved = services.approvals.approve(&owner, requested.id).await;
    let pending = services
        .approvals
        .list(&owner, Some("pending"))
        .await
        .unwrap();

    assert_eq!(approved.unwrap().status, ApprovalStatus::Approved);
    assert_eq!(pending.len(), 0);
    assert_eq!(services.watchlist.list(&owner).await.unwrap().len(), 0);
}
