use pandu_application::sales::{ListDuplicateSalesUseCase, ListSalesUseCase, SaleListInput};
use pandu_testkit::kitchen_world::{KitchenPorts, kitchen_owner};

#[tokio::test]
async fn a_business_without_sales_gets_empty_views() {
    let ports = KitchenPorts::default();

    let page = ListSalesUseCase::new(ports.store.clone())
        .execute(&kitchen_owner(1), SaleListInput::default())
        .await
        .unwrap();
    let duplicates = ListDuplicateSalesUseCase::new(ports.store.clone())
        .execute(&kitchen_owner(1))
        .await
        .unwrap();

    assert_eq!((page.records.len(), page.info.total_pages), (0, 0));
    assert_eq!((duplicates.count, duplicates.rows.len()), (0, 0));
}
