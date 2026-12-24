use chrono::TimeDelta;
use pandu_application::sales::{
    CommitImportUseCase, ImportError, PreviewImportUseCase, SalesError,
};
use pandu_domain::StorageError;
use pandu_domain::menu::MenuRepository;
use pandu_domain::ports::PREVIEW_TTL;
use pandu_testkit::kitchen_world::{KitchenPorts, kitchen_owner, sample_menu, sample_sale};
use pandu_testkit::text_table;

async fn previewed() -> (KitchenPorts, String) {
    let ports = KitchenPorts::default();
    ports
        .store
        .seed_menu(sample_menu(kitchen_owner(1).business_id, 1, "Cappuccino"));
    ports.reader.answer_with(text_table(&[
        &["tanggal", "produk", "jumlah", "pendapatan"],
        &["2026-12-16", "Cappuccino", "2", "48000"],
        &["2026-12-17", "Cappuccino", "1", "24000"],
        &["2026-12-17", "Teh", "1", "1"],
    ]));
    let token = PreviewImportUseCase::new(
        ports.store.clone(),
        ports.store.clone(),
        ports.reader.clone(),
        ports.previews.clone(),
        ports.clock.clone(),
    )
    .execute(&kitchen_owner(1), "a.csv", "x")
    .await
    .unwrap()
    .token;
    (ports, token)
}

async fn committed(ports: &KitchenPorts, owner: u128, token: &str) -> Result<usize, SalesError> {
    CommitImportUseCase::new(
        ports.store.clone(),
        ports.previews.clone(),
        ports.clock.clone(),
    )
    .execute(&kitchen_owner(owner), token)
    .await
}

fn refused() -> Result<usize, SalesError> {
    Err(SalesError::Import(ImportError::UnknownToken))
}

#[tokio::test]
async fn valid_rows_are_saved_once_and_the_token_dies() {
    let (ports, token) = previewed().await;

    assert_eq!(committed(&ports, 1, &token).await, Ok(2));
    assert_eq!(committed(&ports, 1, &token).await, refused());
    assert_eq!(ports.store.stored_sales().len(), 2);
}

#[tokio::test]
async fn a_token_is_useless_to_another_business_and_stays_usable() {
    let (ports, token) = previewed().await;

    assert_eq!(committed(&ports, 2, &token).await, refused());
    for wrong in ["", "token-99", &"x".repeat(129)] {
        assert_eq!(committed(&ports, 1, wrong).await, refused(), "{wrong}");
    }
    assert_eq!(committed(&ports, 1, &token).await, Ok(2));
}

#[tokio::test]
async fn an_expired_preview_saves_nothing() {
    let (ports, token) = previewed().await;
    ports
        .clock
        .advance(TimeDelta::from_std(PREVIEW_TTL).unwrap());

    assert_eq!(committed(&ports, 1, &token).await, refused());
    assert_eq!(ports.store.stored_sales().len(), 0);
}

#[tokio::test]
async fn rows_saved_in_the_meantime_are_not_saved_twice() {
    let (ports, token) = previewed().await;
    let item = ports.store.menu_items().remove(0);
    ports
        .store
        .seed_sale(sample_sale(&item, 50, "2026-12-16", 2));

    assert_eq!(committed(&ports, 1, &token).await, Ok(1));
    assert_eq!(ports.store.stored_sales().len(), 2);
}

#[tokio::test]
async fn a_menu_deleted_after_the_preview_stops_the_whole_import() {
    let (ports, token) = previewed().await;
    let business = kitchen_owner(1).business_id;
    let item = ports.store.menu_items().remove(0);
    ports.store.delete(business, item.id).await.unwrap();

    assert_eq!(
        committed(&ports, 1, &token).await,
        Err(SalesError::MenuChanged)
    );
    assert_eq!(ports.store.stored_sales().len(), 0);
    assert!(ports.previews.preview_of(business).is_none());
}

#[tokio::test]
async fn a_failed_save_gives_the_preview_back() {
    let (ports, token) = previewed().await;
    ports.store.fail_inserts_with(StorageError::Unavailable);

    assert_eq!(
        committed(&ports, 1, &token).await,
        Err(SalesError::Infrastructure(StorageError::Unavailable))
    );
    assert_eq!(committed(&ports, 1, &token).await, Ok(2));
}
