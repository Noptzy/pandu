#[path = "common/kitchen_write.rs"]
mod kitchen_write;

use axum::http::StatusCode;
use kitchen_write::write;
use pandu_testkit::auth_server::auth_fixture;

const SALE_URL: &str = "/api/sales/9d473a18-2c5b-4e62-8f90-6b1d4c285a1e";

#[tokio::test]
async fn a_sale_is_deleted_once() {
    let fixture = auth_fixture();

    write(fixture.server.delete(SALE_URL))
        .await
        .assert_status(StatusCode::NO_CONTENT);
    write(fixture.server.delete(SALE_URL))
        .await
        .assert_status(StatusCode::NOT_FOUND);

    assert_eq!(fixture.kitchen.store.stored_sales().len(), 0);
}
