use std::time::Duration;

use pandu_application::assistant::{
    ModelClient, ModelError, ModelMessage, ModelReply, ModelRequest,
};
use pandu_infrastructure::config::Secret;
use pandu_infrastructure::model::gemini_client::MAX_REPLY_BYTES;
use pandu_infrastructure::model::{GeminiClient, GeminiSettings};
use pandu_testkit::{FakeGeminiApi, GeminiBehavior, LEAKY_MODEL_BODY, gemini_text};

const KEY: &str = "kunci-uji";

fn settings(api: &FakeGeminiApi) -> GeminiSettings {
    let models = vec!["utama".to_owned(), "cadangan".to_owned()];
    GeminiSettings {
        base_url: api.base_url.clone(),
        ..GeminiSettings::new(Some(Secret::new(KEY.to_owned())), models)
    }
}

fn request() -> ModelRequest {
    ModelRequest {
        instruction: "aturan".to_owned(),
        messages: vec![ModelMessage::User("halo".to_owned())],
        tools: Vec::new(),
    }
}

async fn ask(settings: GeminiSettings) -> Result<ModelReply, ModelError> {
    GeminiClient::new(settings)
        .unwrap()
        .generate(&request())
        .await
}

fn asked(api: &FakeGeminiApi) -> Vec<String> {
    api.calls().into_iter().map(|call| call.model).collect()
}

#[tokio::test]
async fn a_good_answer_comes_from_the_first_model_with_the_key_in_a_header() {
    let api = FakeGeminiApi::start([GeminiBehavior::Reply(gemini_text("Halo"))]).await;

    let reply = ask(settings(&api)).await.unwrap();

    assert_eq!(reply.text.as_deref(), Some("Halo"));
    assert_eq!(asked(&api), ["utama"]);
    assert_eq!(api.calls()[0].key.as_deref(), Some(KEY));
    assert_eq!(api.calls()[0].body["contents"][0]["role"], "user");
}

#[tokio::test]
async fn failures_of_the_first_model_move_on_to_the_next() {
    for first in [
        GeminiBehavior::Status(503),
        GeminiBehavior::Status(429),
        GeminiBehavior::Status(404),
        GeminiBehavior::BrokenJson,
    ] {
        let next = GeminiBehavior::Reply(gemini_text("cadangan menjawab"));
        let api = FakeGeminiApi::start([first.clone(), next]).await;

        let reply = ask(settings(&api)).await.unwrap();

        assert_eq!(
            reply.text.as_deref(),
            Some("cadangan menjawab"),
            "{first:?}"
        );
        assert_eq!(asked(&api), ["utama", "cadangan"]);
    }
}

#[tokio::test]
async fn when_every_model_fails_the_error_carries_no_provider_text() {
    for (behavior, wanted) in [
        (GeminiBehavior::Status(503), ModelError::Unavailable),
        (GeminiBehavior::BrokenJson, ModelError::Malformed),
        (
            GeminiBehavior::Reply(serde_json::json!({"candidates": []})),
            ModelError::Malformed,
        ),
    ] {
        let api = FakeGeminiApi::start([behavior.clone(), behavior]).await;

        let failed = ask(settings(&api)).await.unwrap_err();

        assert_eq!(failed, wanted);
        assert!(!failed.to_string().contains(LEAKY_MODEL_BODY));
    }
}

#[tokio::test]
async fn an_oversized_reply_is_dropped_and_the_next_model_tried() {
    let huge = GeminiBehavior::Reply(gemini_text(&"a".repeat(MAX_REPLY_BYTES)));
    let large = "b".repeat(MAX_REPLY_BYTES / 2);
    let api = FakeGeminiApi::start([huge, GeminiBehavior::Reply(gemini_text(&large))]).await;

    let reply = ask(settings(&api)).await.unwrap();

    assert_eq!(reply.text, Some(large));
    assert_eq!(asked(&api), ["utama", "cadangan"]);
}

#[tokio::test]
async fn a_refused_key_stops_the_chain() {
    let api = FakeGeminiApi::start([GeminiBehavior::Status(403)]).await;

    let failed = ask(settings(&api)).await;

    assert_eq!(failed, Err(ModelError::Rejected));
    assert_eq!(asked(&api), ["utama"]);
}

#[tokio::test]
async fn a_slow_model_is_cut_off_and_the_next_one_tried() {
    let slow = GeminiBehavior::Slow(Duration::from_secs(5));
    let next = GeminiBehavior::Reply(gemini_text("tepat waktu"));
    let api = FakeGeminiApi::start([slow, next]).await;
    let quick = GeminiSettings {
        call_timeout: Duration::from_millis(200),
        ..settings(&api)
    };

    let reply = ask(quick).await.unwrap();

    assert_eq!(reply.text.as_deref(), Some("tepat waktu"));
}

#[tokio::test]
async fn the_whole_chain_has_a_time_budget() {
    let slow = GeminiBehavior::Slow(Duration::from_secs(5));
    let api = FakeGeminiApi::start([slow.clone(), slow]).await;
    let tight = GeminiSettings {
        chain_budget: Duration::from_millis(200),
        ..settings(&api)
    };

    let failed = ask(tight).await;

    assert_eq!(failed, Err(ModelError::TimedOut));
}

#[tokio::test]
async fn without_a_key_or_models_nothing_is_sent() {
    let api = FakeGeminiApi::start([]).await;
    let keyless = GeminiSettings {
        api_key: None,
        ..settings(&api)
    };
    let blank = GeminiSettings {
        api_key: Some(Secret::new("   ".to_owned())),
        ..settings(&api)
    };
    let modelless = GeminiSettings {
        models: Vec::new(),
        ..settings(&api)
    };

    for unusable in [keyless, blank, modelless] {
        let client = GeminiClient::new(unusable).unwrap();

        assert!(!client.is_configured());
        assert_eq!(
            client.generate(&request()).await,
            Err(ModelError::NotConfigured)
        );
    }
    assert_eq!(api.calls(), []);
}

#[tokio::test]
async fn an_unreachable_server_is_unavailable() {
    let api = FakeGeminiApi::start([]).await;
    let nowhere = GeminiSettings {
        base_url: "http://127.0.0.1:1/v1beta".to_owned(),
        ..settings(&api)
    };

    assert_eq!(ask(nowhere).await, Err(ModelError::Unavailable));
}
