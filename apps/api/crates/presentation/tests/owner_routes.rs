#[path = "common/fixture.rs"]
mod fixture;

use std::collections::BTreeSet;

use fixture::fixture;
use serde_json::Value;

const HEADER: &str = "Idempotency-Key";

fn keys_accepted(operation: &Value) -> usize {
    let parameters = operation["parameters"].as_array();
    parameters.map_or(0, |parameters| {
        parameters
            .iter()
            .filter(|parameter| parameter["name"] == HEADER)
            .count()
    })
}

#[tokio::test]
async fn exactly_the_owner_operations_that_change_data_accept_the_key() {
    let document = fixture(true)
        .0
        .get("/api/openapi.json")
        .await
        .json::<Value>();

    let mut accepting = BTreeSet::new();
    for item in document["paths"].as_object().unwrap().values() {
        for operation in item.as_object().unwrap().values() {
            match keys_accepted(operation) {
                0 => {}
                1 => {
                    accepting.insert(operation["operationId"].as_str().unwrap().to_owned());
                }
                more => panic!("{more} keys on {}", operation["operationId"]),
            }
        }
    }

    let expected = [
        "addWatchlistItem",
        "approveApproval",
        "createMenuItem",
        "createSale",
        "deleteBusiness",
        "deleteMenuItem",
        "deleteSale",
        "importSales",
        "previewSalesImport",
        "rejectApproval",
        "removeWatchlistItem",
        "requestDuplicateRemoval",
        "requestProductionPlan",
        "setProductionWeights",
        "updateBusiness",
        "updateMenuItem",
    ];
    assert_eq!(accepting, expected.map(str::to_owned).into());
}
