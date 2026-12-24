use pandu_application::assistant::{AssistantCatalog, AssistantError, Caller, TurnCommand};
use pandu_domain::StorageError;
use pandu_testkit::OfflineAssistant;

#[tokio::test]
async fn every_message_is_refused_as_unavailable() {
    let caller = Caller {
        owner: None,
        address: "203.0.113.7".to_owned(),
    };

    let refused = OfflineAssistant
        .prepare(caller, TurnCommand::default())
        .await;

    assert_eq!(
        refused.err(),
        Some(AssistantError::Infrastructure(StorageError::Unavailable))
    );
}
