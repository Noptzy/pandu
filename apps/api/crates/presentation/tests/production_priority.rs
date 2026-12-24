#[path = "common/kitchen_read.rs"]
mod kitchen_read;

use kitchen_read::read;
use pandu_testkit::auth_server::auth_fixture;
use serde_json::Value;

#[tokio::test]
async fn the_priority_explains_rank_score_shares_and_quantity() {
    let fixture = auth_fixture();

    let response = read(&fixture, "/api/production/priority").await;

    response.assert_status_ok();
    response.assert_header("cache-control", "no-store");
    let data = &response.json::<Value>()["data"];
    assert_eq!(data["planDate"], "2026-12-19");
    assert_eq!(data["periodDays"], 30);
    assert_eq!(data["salesRows"], 1);
    assert_eq!(data["items"][0]["rank"], 1);
    assert_eq!(data["items"][0]["name"], "Cappuccino");
    assert_eq!(data["items"][0]["contributions"][0]["criterion"], "jual");
    assert_eq!(
        data["items"][0]["contributions"].as_array().unwrap().len(),
        6
    );
    assert_eq!(data["totalQuantity"], data["items"][0]["quantity"]);
}
