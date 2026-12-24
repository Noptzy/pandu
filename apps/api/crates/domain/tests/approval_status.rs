use chrono::DateTime;
use pandu_domain::approval::{ApprovalState, ApprovalStatus, Decision, UnknownStatus};
use uuid::Uuid;

fn decision() -> Decision {
    Decision {
        decided_by: Uuid::from_u128(5),
        decided_at: DateTime::from_timestamp(200, 0).expect("valid timestamp"),
    }
}

#[test]
fn there_are_exactly_three_statuses() {
    assert_eq!(
        ApprovalStatus::ALL,
        [
            ApprovalStatus::Pending,
            ApprovalStatus::Approved,
            ApprovalStatus::Rejected
        ]
    );
}

#[test]
fn names_round_trip_for_every_status() {
    for status in ApprovalStatus::ALL {
        assert_eq!(status.as_str().parse::<ApprovalStatus>(), Ok(status));
    }
}

#[test]
fn unknown_names_are_rejected_with_the_given_text() {
    for name in [
        "",
        "Pending",
        " pending",
        "approved ",
        "menunggu",
        "done",
        "rejected\n",
    ] {
        assert_eq!(
            name.parse::<ApprovalStatus>(),
            Err(UnknownStatus(name.to_owned()))
        );
    }
}

#[test]
fn statuses_display_in_plain_indonesian() {
    assert_eq!(ApprovalStatus::Pending.to_string(), "menunggu");
    assert_eq!(ApprovalStatus::Approved.to_string(), "disetujui");
    assert_eq!(ApprovalStatus::Rejected.to_string(), "ditolak");
}

#[test]
fn the_unknown_status_message_quotes_the_text() {
    assert_eq!(
        UnknownStatus("x".to_owned()).to_string(),
        "status persetujuan \"x\" tidak dikenal"
    );
}

#[test]
fn every_state_maps_to_its_status() {
    let approved = ApprovalState::Approved {
        decision: decision(),
        executed_at: None,
    };
    let rejected = ApprovalState::Rejected {
        decision: decision(),
    };

    assert_eq!(ApprovalState::Pending.status(), ApprovalStatus::Pending);
    assert_eq!(approved.status(), ApprovalStatus::Approved);
    assert_eq!(rejected.status(), ApprovalStatus::Rejected);
}

#[test]
fn only_decided_states_expose_a_decision() {
    let approved = ApprovalState::Approved {
        decision: decision(),
        executed_at: None,
    };
    let rejected = ApprovalState::Rejected {
        decision: decision(),
    };

    assert_eq!(ApprovalState::Pending.decision(), None);
    assert_eq!(approved.decision(), Some(decision()));
    assert_eq!(rejected.decision(), Some(decision()));
}
