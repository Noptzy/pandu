#[path = "common/kitchen_read.rs"]
mod kitchen_read;

use kitchen_read::read;
use pandu_testkit::auth_server::auth_fixture;
use serde_json::{Value, json};

#[tokio::test]
async fn a_business_that_chose_nothing_sees_the_best_seller_weights() {
    let fixture = auth_fixture();

    let body = read(&fixture, "/api/production/weights")
        .await
        .json::<Value>();

    assert_eq!(
        body,
        json!({"data": {"preset": "terlaris", "weights": {
            "jual": 35, "margin": 15, "tumbuh": 20, "putar": 15, "biaya": 5, "basi": 10
        }}})
    );
}
