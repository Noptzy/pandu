use chrono::{TimeZone, Utc};
use pandu_application::sales::{CreateSaleUseCase, SaleInput, SalesError};
use pandu_domain::sales::{SaleFieldError, SaleRecord};
use pandu_testkit::kitchen_world::{KitchenPorts, kitchen_owner, sample_menu};
use uuid::Uuid;

fn seeded() -> (KitchenPorts, Uuid) {
    let ports = KitchenPorts::default();
    let item = sample_menu(kitchen_owner(1).business_id, 1, "Cappuccino");
    ports.store.seed_menu(item.clone());
    (ports, item.id)
}

fn input(item: Uuid, date: &str) -> SaleInput {
    SaleInput {
        date: Some(date.to_owned()),
        menu_item_id: Some(item.to_string()),
        quantity: Some(3),
        revenue: Some(72_000),
    }
}

async fn created(
    ports: &KitchenPorts,
    owner: u128,
    input: SaleInput,
) -> Result<SaleRecord, SalesError> {
    CreateSaleUseCase::new(
        ports.store.clone(),
        ports.store.clone(),
        ports.clock.clone(),
    )
    .execute(&kitchen_owner(owner), input)
    .await
}

#[tokio::test]
async fn a_sale_is_stored_with_the_menu_name() {
    let (ports, item) = seeded();

    let record = created(&ports, 1, input(item, "2026-12-17")).await.unwrap();

    assert_eq!(record.product_name, "Cappuccino");
    assert_eq!(ports.store.stored_sales(), [record.sale]);
}

#[tokio::test]
async fn an_identical_sale_may_be_recorded_twice() {
    let (ports, item) = seeded();

    created(&ports, 1, input(item, "2026-12-17")).await.unwrap();
    created(&ports, 1, input(item, "2026-12-17")).await.unwrap();

    assert_eq!(ports.store.stored_sales().len(), 2);
}

#[tokio::test]
async fn the_menu_of_another_business_is_unknown_here() {
    let (ports, item) = seeded();

    let result = created(&ports, 2, input(item, "2026-12-17")).await;

    assert_eq!(result, Err(SalesError::UnknownMenuItem));
    assert_eq!(ports.store.stored_sales().len(), 0);
}

#[tokio::test]
async fn every_missing_field_is_reported() {
    let (ports, _) = seeded();

    let result = created(&ports, 1, SaleInput::default()).await;

    assert_eq!(
        result,
        Err(SalesError::InvalidInput(vec![
            SaleFieldError::DateInvalid,
            SaleFieldError::MenuItemRequired,
            SaleFieldError::QuantityInvalid,
            SaleFieldError::RevenueInvalid,
        ]))
    );
}

#[tokio::test]
async fn today_follows_the_jakarta_calendar() {
    let (ports, item) = seeded();
    ports
        .clock
        .set(Utc.with_ymd_and_hms(2026, 12, 17, 17, 30, 0).unwrap());

    assert!(created(&ports, 1, input(item, "2026-12-18")).await.is_ok());
    assert_eq!(
        created(&ports, 1, input(item, "2026-12-19")).await,
        Err(SalesError::InvalidInput(vec![SaleFieldError::DateInFuture]))
    );
}
