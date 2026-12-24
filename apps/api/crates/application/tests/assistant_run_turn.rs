use pandu_application::assistant::phrases::DATA_UNREACHABLE;
use pandu_application::assistant::{AssistantEvent, ModelError, ModelMessage, TurnCommand};
use pandu_domain::StorageError;
use pandu_domain::conversation::{AnswerMode, StepStatus};
use pandu_testkit::assistant_world::{AssistantWorld, assistant_world};
use pandu_testkit::decision_world::owner;
use pandu_testkit::kitchen_world::{sample_menu, sample_sale};
use pandu_testkit::{FakeModel, RecordingSink, text_reply, tool_reply};
use serde_json::json;

const COMPARE: &str = "Bandingkan Coblong, Lengkong, dan Sukajadi untuk kedai kopi";

fn save_call() -> pandu_application::assistant::ModelReply {
    tool_reply(&[(
        "save_watchlist",
        json!({"kecamatan": ["Coblong"], "approved": true}),
    )])
}

fn saved(world: &AssistantWorld) -> usize {
    world.ports.watchlist.items().len()
}

fn signin_asked(sink: &RecordingSink) -> bool {
    sink.kinds().contains(&"signin")
}

#[tokio::test]
async fn a_write_call_from_the_model_only_creates_an_approval() {
    let model = FakeModel::replying([Ok(save_call()), Ok(text_reply("Sudah tersimpan."))]);
    let world = assistant_world(model.clone());

    let sink = world.ask(Some(owner(1)), "Simpan Coblong").await;

    assert_eq!(sink.approvals().len(), 1);
    assert_eq!(saved(&world), 0);
    assert_eq!(sink.answer().unwrap().1, AnswerMode::Model);
    let second = model.requests()[1].messages.clone();
    let Some(ModelMessage::Results(results)) = second.last() else {
        panic!("the tool result goes back to the model");
    };
    assert_eq!(
        results[0].response["result"]["status"],
        "menunggu_persetujuan"
    );
}

#[tokio::test]
async fn production_write_calls_from_the_model_change_nothing() {
    let model = FakeModel::replying([
        Ok(tool_reply(&[
            ("save_production_plan", json!({})),
            ("delete_duplicate_sales", json!({})),
        ])),
        Ok(text_reply("Menunggu persetujuanmu.")),
    ]);
    let world = assistant_world(model);
    let item = sample_menu(owner(1).business_id, 1, "Es Kopi Susu");
    world.ports.kitchen.store.seed_menu(item.clone());
    for id in [10, 11] {
        let sale = sample_sale(&item, id, "2026-12-17", 20);
        world.ports.kitchen.store.seed_sale(sale);
    }

    let sink = world.ask(Some(owner(1)), "Rapikan usahaku").await;

    assert_eq!(sink.approvals().len(), 2);
    assert_eq!(world.ports.kitchen.store.stored_sales().len(), 2);
    assert_eq!(world.ports.kitchen.production.plans().len(), 0);
}

#[tokio::test]
async fn a_visitor_whose_model_calls_a_write_tool_is_invited_to_sign_in() {
    let model = FakeModel::replying([Ok(save_call()), Ok(text_reply("Masuk dulu."))]);
    let world = assistant_world(model);

    let sink = world.ask(None, "Bagus tidak Coblong?").await;

    assert!(signin_asked(&sink));
    assert_eq!(sink.approvals().len(), 0);
    assert_eq!(world.ports.approvals.all().len(), 0);
    assert_eq!(sink.finished()[0].1, StepStatus::Failed);
    assert_eq!(world.conversations.turns().len(), 0);
}

#[tokio::test]
async fn every_model_failure_falls_back_to_local_mode() {
    for error in [
        ModelError::Unavailable,
        ModelError::TimedOut,
        ModelError::Rejected,
        ModelError::Malformed,
    ] {
        let world = assistant_world(FakeModel::replying([Err(error)]));

        let sink = world.ask(Some(owner(1)), COMPARE).await;

        let (text, mode) = sink.answer().unwrap();
        assert_eq!(mode, AnswerMode::Local, "{error}");
        assert!(text.contains("Coblong"), "{text}");
        assert_eq!(sink.approvals().len(), 1);
        assert_eq!(saved(&world), 0);
    }
}

#[tokio::test]
async fn a_failure_after_the_model_already_asked_does_not_ask_twice() {
    let model = FakeModel::replying([Ok(save_call()), Err(ModelError::Unavailable)]);
    let world = assistant_world(model);

    let sink = world.ask(Some(owner(1)), "Simpan Coblong").await;

    assert_eq!(sink.answer().unwrap().1, AnswerMode::Local);
    assert_eq!(world.ports.approvals.all().len(), 1);
}

#[tokio::test]
async fn an_owner_turn_is_stored_with_steps_and_given_back_to_the_model() {
    let model = FakeModel::replying([Ok(save_call()), Ok(text_reply("Pertama."))]);
    let world = assistant_world(model.clone());

    let first = world.ask(Some(owner(1)), "Simpan Coblong").await;
    let AssistantEvent::Conversation(id) = first.events()[0].clone() else {
        panic!("the stream starts with the conversation");
    };
    let command = TurnCommand {
        message: "Lalu?".to_owned(),
        conversation_id: Some(id.to_string()),
        profile: None,
    };
    world.send(Some(owner(1)), command).await.unwrap();

    let stored = world.conversations.turns();
    assert_eq!(stored[0].answer, "Pertama.");
    assert_eq!(stored[0].steps.len(), 1);
    let replayed = model.requests().last().unwrap().messages.clone();
    assert_eq!(
        replayed[..2],
        [
            ModelMessage::User("Simpan Coblong".to_owned()),
            ModelMessage::Assistant("Pertama.".to_owned()),
        ]
    );
}

#[tokio::test]
async fn unreachable_data_ends_with_a_plain_error_and_no_answer() {
    let world = assistant_world(FakeModel::unconfigured());
    let store = world.ports.kitchen.store.clone();
    store.fail_with(StorageError::Unavailable);

    let sink = world.ask(Some(owner(1)), "Cek stok").await;

    assert_eq!(sink.answer(), None);
    assert_eq!(
        sink.events().last(),
        Some(&AssistantEvent::Error(DATA_UNREACHABLE.to_owned()))
    );
}

#[tokio::test]
async fn a_lost_conversation_write_still_answers() {
    let world = assistant_world(FakeModel::unconfigured());
    world
        .conversations
        .fail_appends_with(StorageError::Unavailable);

    let sink = world.ask(Some(owner(1)), COMPARE).await;

    assert!(sink.answer().is_some());
}
