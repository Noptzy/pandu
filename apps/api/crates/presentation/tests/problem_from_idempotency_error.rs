use pandu_application::idempotency::IdempotencyError;
use pandu_domain::StorageError;
use pandu_presentation::problem::ApiError;

#[test]
fn both_refusals_are_conflicts_on_the_header() {
    for (error, code) in [
        (IdempotencyError::StillRunning, "REQUEST_STILL_RUNNING"),
        (IdempotencyError::KeyReused, "IDEMPOTENCY_KEY_REUSED"),
    ] {
        let ApiError::Conflict(issue) = ApiError::from(error) else {
            panic!("expected a conflict for {code}");
        };

        assert_eq!(issue.location, "header.Idempotency-Key");
        assert_eq!(issue.code, code);
    }
}

#[test]
fn a_storage_outage_stays_a_service_error() {
    let outage = ApiError::from(IdempotencyError::Infrastructure(StorageError::Unavailable));

    assert!(matches!(outage, ApiError::Unavailable));
}
