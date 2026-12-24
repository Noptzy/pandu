use pandu_testkit::FakeModel;
use pandu_testkit::assistant_world::assistant_world;
use pandu_testkit::decision_world::owner;
use pandu_testkit::kitchen_world::{sample_menu, sample_sale};

const COMPARE: &str = "Bandingkan Coblong, Lengkong, dan Sukajadi untuk kedai kopi";

#[tokio::test]
async fn an_owner_turn_keeps_its_map_and_the_approvals_it_asked_for() {
    let world = assistant_world(FakeModel::unconfigured());

    let sink = world.ask(Some(owner(1)), COMPARE).await;

    let stored = world.conversations.turns();
    let asked: Vec<_> = sink.approvals().iter().map(|view| view.id).collect();
    assert_eq!(stored[0].map.as_ref().unwrap().compare.len(), 3);
    assert_eq!(stored[0].approvals, asked);
    assert_eq!(stored[0].production, []);
}

#[tokio::test]
async fn a_production_table_is_sent_and_stored_with_the_turn() {
    let world = assistant_world(FakeModel::unconfigured());
    let item = sample_menu(owner(1).business_id, 1, "Es Kopi Susu");
    world.ports.kitchen.store.seed_menu(item.clone());
    let sale = sample_sale(&item, 10, "2026-12-17", 20);
    world.ports.kitchen.store.seed_sale(sale);

    let sink = world.ask(Some(owner(1)), "Susun produksi besok").await;

    let kinds = sink.kinds();
    let table = kinds.iter().position(|kind| *kind == "production").unwrap();
    let asked = kinds.iter().position(|kind| *kind == "approval").unwrap();
    assert!(table < asked, "{kinds:?}");
    let stored = world.conversations.turns();
    assert_eq!(stored[0].production[0].name, "Es Kopi Susu");
    assert_eq!(stored[0].map, None);
}
