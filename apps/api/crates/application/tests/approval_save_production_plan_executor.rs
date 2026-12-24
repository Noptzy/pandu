use pandu_application::approval::ActionFailure;
use pandu_application::assistant::ToolContext;
use pandu_domain::area::Profile;
use pandu_domain::menu::MenuRepository;
use pandu_testkit::FakeModel;
use pandu_testkit::assistant_world::assistant_world;
use pandu_testkit::decision_world::{approve_approval, owner};
use pandu_testkit::kitchen_world::{sample_menu, sample_sale};
use serde_json::json;
use uuid::Uuid;

#[tokio::test]
async fn a_plan_is_refused_when_a_dish_on_its_card_was_deleted() {
    let world = assistant_world(FakeModel::unconfigured());
    let business = owner(1).business_id;
    let store = &world.ports.kitchen.store;
    for (id, name) in [(1, "Es Kopi Susu"), (2, "Roti Bakar")] {
        let item = sample_menu(business, id, name);
        store.seed_menu(item.clone());
        store.seed_sale(sample_sale(&item, id + 10, "2026-12-18", 20));
    }
    let context = ToolContext {
        owner: Some(owner(1)),
        profile: Profile::Coffee,
    };
    let asked = world
        .tools()
        .run("save_production_plan", &context, &json!({}))
        .await
        .unwrap();
    store.delete(business, Uuid::from_u128(2)).await.unwrap();

    let refused = approve_approval(&world.ports)
        .execute(&owner(1), asked.approvals[0].id)
        .await;

    assert!(format!("{refused:?}").contains(&format!("{:?}", ActionFailure::MenuGone)));
    assert_eq!(world.ports.kitchen.production.plans().len(), 0);
}
