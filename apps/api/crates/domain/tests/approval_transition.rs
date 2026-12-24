mod approval_support;

use approval_support::{approved, at, executed, id, owner, pending, rejected};
use pandu_domain::approval::{Actor, ApprovalState, ApprovalStatus, Decision};

fn owner_decision() -> Decision {
    Decision {
        decided_by: owner().user_id,
        decided_at: at(20),
    }
}

#[test]
fn approving_a_pending_request_records_who_and_when() {
    let approval = approved();

    assert_eq!(approval.status(), ApprovalStatus::Approved);
    assert_eq!(approval.state().decision(), Some(owner_decision()));
    assert_eq!(approval.state().executed_at(), None);
}

#[test]
fn rejecting_a_pending_request_records_who_and_when() {
    let approval = rejected();

    assert_eq!(approval.status(), ApprovalStatus::Rejected);
    assert_eq!(approval.state().decision(), Some(owner_decision()));
    assert_eq!(approval.state().executed_at(), None);
}

#[test]
fn executing_an_approved_request_records_the_time_and_keeps_the_decision() {
    let approval = executed();

    assert_eq!(approval.status(), ApprovalStatus::Approved);
    assert_eq!(approval.state().executed_at(), Some(at(30)));
    assert_eq!(approval.state().decision(), Some(owner_decision()));
}

#[test]
fn a_member_of_the_same_business_can_decide_and_is_the_one_recorded() {
    let colleague = Actor {
        user_id: id(77),
        business_id: owner().business_id,
    };
    let mut approval = pending();

    approval.approve(colleague, at(21)).expect("approve");

    assert_eq!(
        approval.state(),
        &ApprovalState::Approved {
            decision: Decision {
                decided_by: id(77),
                decided_at: at(21),
            },
            executed_at: None,
        }
    );
}

#[test]
fn a_rejected_request_never_gets_an_execution_time() {
    assert_eq!(rejected().state().executed_at(), None);
}

#[test]
fn the_request_time_and_identity_survive_every_transition() {
    for approval in [approved(), rejected(), executed()] {
        assert_eq!(approval.requested_at(), at(10));
        assert_eq!(approval.id(), id(50));
        assert_eq!(approval.business_id(), owner().business_id);
    }
}
