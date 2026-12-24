use std::time::Duration;

use pandu_application::assistant::{AssistantError, InvalidTurn};
use pandu_domain::StorageError;

#[test]
fn keeps_the_cause_of_an_invalid_turn_and_of_a_storage_failure() {
    let invalid = AssistantError::from(InvalidTurn::EmptyMessage);
    let storage = AssistantError::from(StorageError::Unavailable);

    assert_eq!(invalid, AssistantError::Invalid(InvalidTurn::EmptyMessage));
    assert_eq!(invalid.to_string(), "pesan kosong");
    assert_eq!(
        storage,
        AssistantError::Infrastructure(StorageError::Unavailable)
    );
}

#[test]
fn every_error_has_its_own_message() {
    let messages = [
        AssistantError::from(InvalidTurn::MessageTooLong).to_string(),
        AssistantError::from(InvalidTurn::UnknownProfile).to_string(),
        AssistantError::from(InvalidTurn::BadConversation).to_string(),
        AssistantError::ConversationNotFound.to_string(),
        AssistantError::RateLimited {
            retry_after: Duration::from_secs(1),
        }
        .to_string(),
    ];

    for (index, message) in messages.iter().enumerate() {
        assert_ne!(message, "");
        assert!(!messages[index + 1..].contains(message));
    }
}
