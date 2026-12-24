use pandu_application::assistant::model_loop::{MAX_MODEL_CALLS, MAX_TOOL_CALLS};
use pandu_application::assistant::phrases::STEP_LIMIT;
use pandu_domain::conversation::AnswerMode;
use pandu_testkit::assistant_world::assistant_world;
use pandu_testkit::decision_world::owner;
use pandu_testkit::{FakeModel, text_reply, tool_reply};
use serde_json::json;

const COMPARE: &str = "Bandingkan Coblong, Lengkong, dan Sukajadi untuk kedai kopi";

#[tokio::test]
async fn a_model_that_keeps_calling_tools_is_stopped() {
    let again = tool_reply(&[("find_areas", json!({}))]);
    let model = FakeModel::repeating(again);
    let world = assistant_world(model.clone());

    let sink = world.ask(None, "Cari terus").await;

    assert_eq!(sink.answer().unwrap().0, STEP_LIMIT);
    assert_eq!(model.requests().len(), MAX_MODEL_CALLS);
}

#[tokio::test]
async fn too_many_calls_in_one_reply_are_not_run_at_all() {
    let calls = vec![("save_watchlist", json!({"kecamatan": ["Coblong"]})); MAX_TOOL_CALLS + 1];
    let world = assistant_world(FakeModel::replying([Ok(tool_reply(&calls))]));

    let sink = world.ask(Some(owner(1)), "Simpan semua").await;

    assert_eq!(sink.answer().unwrap().0, STEP_LIMIT);
    assert_eq!(sink.finished(), []);
    assert_eq!(world.ports.approvals.all().len(), 0);
}

#[tokio::test]
async fn an_unconfigured_model_is_never_called() {
    let model = FakeModel::unconfigured();
    let world = assistant_world(model.clone());

    let sink = world.ask(None, COMPARE).await;

    assert_eq!(sink.answer().unwrap().1, AnswerMode::Local);
    assert_eq!(model.requests(), []);
}

#[tokio::test]
async fn a_blank_model_answer_falls_back_to_local_mode() {
    let world = assistant_world(FakeModel::replying([Ok(text_reply("   "))]));

    let sink = world.ask(None, COMPARE).await;

    assert_eq!(sink.answer().unwrap().1, AnswerMode::Local);
}
