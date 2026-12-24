#[path = "common/kitchen_write.rs"]
mod kitchen_write;

use axum::http::StatusCode;
use kitchen_write::write;
use pandu_testkit::auth_server::auth_fixture;

const MENU_URL: &str = "/api/menu/5b2e91c4-6a0d-4f17-b3d8-2a9c7e15c0f1";

#[tokio::test]
async fn deleting_answers_204_removes_the_sales_and_a_second_call_is_404() {
    let fixture = auth_fixture();

    write(fixture.server.delete(MENU_URL))
        .await
        .assert_status(StatusCode::NO_CONTENT);
    write(fixture.server.delete(MENU_URL))
        .await
        .assert_status(StatusCode::NOT_FOUND);

    assert_eq!(fixture.kitchen.store.menu_items().len(), 0);
    assert_eq!(fixture.kitchen.store.stored_sales().len(), 0);
}
