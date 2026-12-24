use pandu_application::approval::{ActionFailure, ApprovalError};
use pandu_domain::StorageError;
use pandu_domain::approval::{ActionKind, ApprovalStatus, TransitionError};

#[test]
fn a_storage_failure_inside_an_action_is_an_infrastructure_error() {
    let error = ApprovalError::from(ActionFailure::Storage(StorageError::Unavailable));

    assert_eq!(
        error,
        ApprovalError::Infrastructure(StorageError::Unavailable)
    );
}

#[test]
fn other_action_failures_keep_their_reason() {
    let failure = ActionFailure::Unavailable(ActionKind::SaveProductionPlan);

    assert_eq!(
        ApprovalError::from(failure.clone()),
        ApprovalError::Action(failure)
    );
}

#[test]
fn transition_errors_map_to_not_found_or_already_decided() {
    let cases = [
        (TransitionError::ForeignBusiness, ApprovalError::NotFound),
        (
            TransitionError::NotPending(ApprovalStatus::Rejected),
            ApprovalError::AlreadyDecided(ApprovalStatus::Rejected),
        ),
        (
            TransitionError::AlreadyExecuted,
            ApprovalError::AlreadyDecided(ApprovalStatus::Approved),
        ),
    ];

    for (input, expected) in cases {
        assert_eq!(ApprovalError::from(input), expected);
    }
}

#[test]
fn messages_name_no_internals() {
    let error = ApprovalError::Action(ActionFailure::UnknownArea(7));

    assert_eq!(error.to_string(), "area 7 tidak ditemukan");
}
