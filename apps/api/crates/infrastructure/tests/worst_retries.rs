use pandu_application::assistant::{ModelClient, ModelError, ModelMessage, ModelRequest};
use pandu_infrastructure::config::Secret;
use pandu_infrastructure::model::{GeminiClient, GeminiSettings};
use pandu_testkit::{FakeGeminiApi, GeminiBehavior, gemini_text};

fn client(api: &FakeGeminiApi) -> GeminiClient {
    let models = ["satu", "dua", "tiga"].map(str::to_owned).to_vec();
    GeminiClient::new(GeminiSettings {
        base_url: api.base_url.clone(),
        ..GeminiSettings::new(Some(Secret::new("kunci-uji".to_owned())), models)
    })
    .unwrap()
}

fn request() -> ModelRequest {
    ModelRequest {
        instruction: "aturan".to_owned(),
        messages: vec![ModelMessage::User("halo".to_owned())],
        tools: Vec::new(),
    }
}

#[tokio::test]
async fn two_failures_then_a_success_answer_from_the_third_model() {
    let api = FakeGeminiApi::start([
        GeminiBehavior::Status(503),
        GeminiBehavior::Status(429),
        GeminiBehavior::Reply(gemini_text("akhirnya")),
    ])
    .await;

    let reply = client(&api).generate(&request()).await.unwrap();

    assert_eq!(reply.text.as_deref(), Some("akhirnya"));
    assert_eq!(api.calls().len(), 3);
}

#[tokio::test]
async fn a_provider_that_always_fails_is_asked_once_per_model_and_no_more() {
    let api = FakeGeminiApi::start([]).await;

    let result = client(&api).generate(&request()).await;

    assert_eq!(result.unwrap_err(), ModelError::Unavailable);
    assert_eq!(api.calls().len(), 3);
}
