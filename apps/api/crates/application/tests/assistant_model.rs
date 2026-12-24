use pandu_application::assistant::ModelError;

#[test]
fn errors_describe_the_failure_without_any_provider_detail() {
    let errors = [
        ModelError::NotConfigured,
        ModelError::Unavailable,
        ModelError::TimedOut,
        ModelError::Rejected,
        ModelError::Malformed,
    ];
    let messages: Vec<String> = errors.iter().map(ToString::to_string).collect();

    for (index, message) in messages.iter().enumerate() {
        assert_ne!(message, "");
        assert!(!messages[index + 1..].contains(message));
        assert!(!message.to_lowercase().contains("gemini"));
    }
}
