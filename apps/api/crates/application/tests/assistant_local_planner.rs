use pandu_application::assistant::kitchen_phrases::{NO_MENU, PRODUCTION_ACCOUNT_NEEDED};
use pandu_application::assistant::phrases::{ACCOUNT_NEEDED, UNKNOWN_REQUEST, WHICH_AREA};
use pandu_application::assistant::{AssistantEvent, TurnCommand};
use pandu_domain::approval::ActionKind;
use pandu_testkit::assistant_world::{AssistantWorld, assistant_world};
use pandu_testkit::decision_world::owner;
use pandu_testkit::kitchen_world::{sample_menu, sample_sale};
use pandu_testkit::{FakeModel, RecordingSink};

fn stocked() -> AssistantWorld {
    let world = assistant_world(FakeModel::unconfigured());
    let item = sample_menu(owner(1).business_id, 1, "Es Kopi Susu");
    world.ports.kitchen.store.seed_menu(item.clone());
    for id in [10, 11] {
        let sale = sample_sale(&item, id, "2026-12-17", 20);
        world.ports.kitchen.store.seed_sale(sale);
    }
    world
}

fn map_shown(sink: &RecordingSink) -> bool {
    sink.events()
        .iter()
        .any(|event| matches!(event, AssistantEvent::Step { map: Some(_), .. }))
}

async fn answered(world: &AssistantWorld, message: &str) -> (String, Vec<ActionKind>) {
    let sink = world.ask(Some(owner(1)), message).await;
    let kinds = sink.approvals().iter().map(|view| view.kind).collect();
    (sink.answer().unwrap().0, kinds)
}

#[tokio::test]
async fn a_production_request_computes_then_stops_at_the_approval() {
    let world = stocked();

    let (text, kinds) = answered(&world, "Susun rencana produksi besok").await;

    assert_eq!(kinds, [ActionKind::SaveProductionPlan]);
    assert!(text.contains("**1 menu, 42 porsi**"), "{text}");
    assert_eq!(world.ports.kitchen.production.plans().len(), 0);
}

#[tokio::test]
async fn a_duplicate_request_asks_before_removing() {
    let world = stocked();

    let (text, kinds) = answered(&world, "Hapus penjualan ganda").await;

    assert_eq!(kinds, [ActionKind::DeleteDuplicateSales]);
    assert!(text.contains("1 baris"), "{text}");
    assert_eq!(world.ports.kitchen.store.stored_sales().len(), 2);
}

#[tokio::test]
async fn stock_and_sales_questions_only_read() {
    let world = stocked();

    let (stock, none) = answered(&world, "Cek stok dong").await;
    let (sales, also_none) = answered(&world, "Menu apa yang paling laku?").await;

    assert!(stock.contains("Perlu dibuat lagi: Es Kopi Susu"), "{stock}");
    assert!(sales.contains("40 porsi"), "{sales}");
    assert_eq!((none, also_none), (Vec::new(), Vec::new()));
}

#[tokio::test]
async fn an_empty_business_gets_guidance_not_an_error() {
    let world = assistant_world(FakeModel::unconfigured());

    let (text, kinds) = answered(&world, "Susun produksi besok").await;

    assert_eq!(text, NO_MENU);
    assert_eq!(kinds, []);
}

#[tokio::test]
async fn a_visitor_asking_for_production_gets_no_steps() {
    let world = stocked();

    let sink = world.ask(None, "Susun produksi besok").await;

    assert_eq!(sink.answer().unwrap().0, PRODUCTION_ACCOUNT_NEEDED);
    assert_eq!(sink.finished(), []);
}

#[tokio::test]
async fn location_requests_ask_for_what_is_missing() {
    let world = assistant_world(FakeModel::unconfigured());

    assert_eq!(answered(&world, "halo").await.0, UNKNOWN_REQUEST);
    assert_eq!(answered(&world, "simpan dong").await.0, WHICH_AREA);
    let visitor = world.ask(None, "simpan dong").await;
    assert_eq!(visitor.answer().unwrap().0, ACCOUNT_NEEDED);
    assert!(visitor.kinds().contains(&"signin"));
}

#[tokio::test]
async fn fewest_rivals_and_explanations_answer_without_a_model() {
    let world = assistant_world(FakeModel::unconfigured());

    let (fewest, asked) = answered(&world, "Cari yang pesaingnya sedikit").await;
    let (explained, none) = answered(&world, "Kenapa Coblong?").await;

    assert!(fewest.contains("paling sedikit adalah **"), "{fewest}");
    assert!(explained.contains("Coblong"), "{explained}");
    assert_eq!((asked, none), (Vec::new(), Vec::new()));
}

#[tokio::test]
async fn fewest_rivals_ask_to_save_only_when_the_message_says_so() {
    let world = assistant_world(FakeModel::unconfigured());

    let (_, asked) = answered(&world, "Cari yang pesaingnya sedikit lalu simpan").await;

    assert_eq!(asked, [ActionKind::SaveWatchlist; 3]);
    assert_eq!(world.ports.watchlist.items().len(), 0);
}

#[tokio::test]
async fn asking_for_the_map_shows_it_to_owners_and_visitors() {
    let world = assistant_world(FakeModel::unconfigured());

    for caller in [Some(owner(1)), None] {
        let sink = world.ask(caller, "Tunjukkan peta skor kedai kopi").await;

        assert!(map_shown(&sink), "{:?}", sink.events());
        assert_eq!(sink.approvals().len(), 0);
        assert!(sink.answer().is_some());
    }
}

#[tokio::test]
async fn a_reason_about_one_menu_reads_the_stock_and_asks_nothing() {
    let world = stocked();

    let (text, asked) = answered(&world, "Kenapa Es Kopi Susu tidak dibuat?").await;

    assert!(text.contains("Es Kopi Susu"), "{text}");
    assert_eq!(asked, []);
}

#[tokio::test]
async fn a_follow_up_save_uses_the_area_named_before() {
    let world = assistant_world(FakeModel::unconfigured());
    let first = world.ask(Some(owner(1)), "Jelaskan Coblong").await;
    let AssistantEvent::Conversation(id) = first.events()[0].clone() else {
        panic!("the stream starts with the conversation");
    };
    let command = TurnCommand {
        message: "Simpan itu".to_owned(),
        conversation_id: Some(id.to_string()),
        profile: None,
    };

    let sink = world.send(Some(owner(1)), command).await.unwrap();

    assert_eq!(
        sink.approvals()[0].title,
        "Simpan Coblong ke daftar incaran"
    );
}
