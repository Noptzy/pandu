#[path = "common/kitchen_read.rs"]
mod kitchen_read;

use kitchen_read::read;
use pandu_testkit::auth_server::auth_fixture;
use serde_json::{Value, json};

#[tokio::test]
async fn both_lists_describe_their_pages_the_same_way() {
    let fixture = auth_fixture();

    for url in ["/api/menu?pageSize=20", "/api/sales?pageSize=20"] {
        let meta = read(&fixture, url).await.json::<Value>()["meta"].clone();

        assert_eq!(
            meta,
            json!({"page": 1, "pageSize": 20, "totalPages": 1, "totalItems": 1,
                   "isTotalExact": true, "hasNext": false}),
            "{url}"
        );
    }
}
