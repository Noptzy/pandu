use std::collections::BTreeSet;

use pandu_application::business::BusinessView;
use pandu_domain::business::{BusinessStage, CustomerSegment, FnbType, PriceRange, WelcomeProfile};
use pandu_presentation::business::dto::{BusinessEnvelope, BusinessResponse};
use pandu_testkit::sample_account;
use serde_json::json;

#[test]
fn a_blank_business_has_nulls_and_an_empty_customer_list() {
    let account = sample_account("rani@kopi.id", "Kopi Senja");

    let value = serde_json::to_value(BusinessEnvelope {
        data: BusinessResponse::from(&BusinessView::new(&account.business)),
    })
    .unwrap();

    assert_eq!(
        value,
        json!({"data": {
            "id": account.business.id(),
            "name": "Kopi Senja",
            "stage": null,
            "areaId": null,
            "fnbType": null,
            "customers": [],
            "priceRange": null,
            "onboarded": false
        }})
    );
}

#[test]
fn answers_are_shown_with_the_same_keys_the_form_sends() {
    let mut account = sample_account("rani@kopi.id", "Kopi Senja");
    account.business.update_profile(
        WelcomeProfile {
            stage: Some(BusinessStage::Expanding),
            current_area: Some(7),
            fnb_type: Some(FnbType::OnlineKitchen),
            customers: Some(BTreeSet::from([
                CustomerSegment::OfficeWorkers,
                CustomerSegment::Students,
            ])),
            price_range: Some(PriceRange::Budget),
        },
        account.business.updated_at(),
    );

    let response = BusinessResponse::from(&BusinessView::new(&account.business));

    assert_eq!(response.stage.as_deref(), Some("cabang"));
    assert_eq!(response.area_id, Some(7));
    assert_eq!(response.fnb_type.as_deref(), Some("online"));
    assert_eq!(response.customers, ["mahasiswa", "pekerja_kantor"]);
    assert_eq!(response.price_range.as_deref(), Some("ekonomis"));
    assert!(response.onboarded);
}
