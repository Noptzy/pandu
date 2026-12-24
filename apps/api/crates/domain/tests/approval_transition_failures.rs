mod approval_support;

use approval_support::{approved, at, executed, owner, pending, rejected};
use pandu_domain::approval::{Actor, ApprovalStatus, TransitionError};
use uuid::Uuid;

fn another_member() -> Actor {
    Actor {
        user_id: Uuid::from_u128(2),
        business_id: owner().business_id,
    }
}

#[test]
fn approving_twice_is_refused_and_keeps_the_first_decision() {
    let mut approval = approved();

    let error = approval
        .approve(another_member(), at(99))
        .expect_err("twice");

    assert_eq!(error, TransitionError::NotPending(ApprovalStatus::Approved));
    assert_eq!(approval, approved());
}

#[test]
fn rejecting_after_approval_is_refused_and_changes_nothing() {
    let mut approval = approved();

    let error = approval.reject(owner(), at(99)).expect_err("reject");

    assert_eq!(error, TransitionError::NotPending(ApprovalStatus::Approved));
    assert_eq!(approval, approved());
}

#[test]
fn approving_after_rejection_is_refused_and_changes_nothing() {
    let mut approval = rejected();

    let error = approval.approve(owner(), at(99)).expect_err("approve");

    assert_eq!(error, TransitionError::NotPending(ApprovalStatus::Rejected));
    assert_eq!(approval, rejected());
}

#[test]
fn rejecting_twice_is_refused() {
    let mut approval = rejected();

    let error = approval.reject(owner(), at(99)).expect_err("twice");

    assert_eq!(error, TransitionError::NotPending(ApprovalStatus::Rejected));
    assert_eq!(approval, rejected());
}

#[test]
fn deciding_an_executed_request_is_refused() {
    let mut approval = executed();

    assert_eq!(
        approval.approve(owner(), at(99)),
        Err(TransitionError::NotPending(ApprovalStatus::Approved))
    );
    assert_eq!(
        approval.reject(owner(), at(99)),
        Err(TransitionError::NotPending(ApprovalStatus::Approved))
    );
    assert_eq!(approval, executed());
}

#[test]
fn executing_before_approval_is_refused() {
    let mut approval = pending();

    let error = approval.mark_executed(at(30)).expect_err("pending");

    assert_eq!(error, TransitionError::NotApproved(ApprovalStatus::Pending));
    assert_eq!(approval, pending());
}

#[test]
fn executing_a_rejected_request_is_refused() {
    let mut approval = rejected();

    let error = approval.mark_executed(at(30)).expect_err("rejected");

    assert_eq!(
        error,
        TransitionError::NotApproved(ApprovalStatus::Rejected)
    );
    assert_eq!(approval, rejected());
}

#[test]
fn executing_twice_is_refused_and_keeps_the_first_time() {
    let mut approval = executed();

    let error = approval.mark_executed(at(99)).expect_err("twice");

    assert_eq!(error, TransitionError::AlreadyExecuted);
    assert_eq!(approval.state().executed_at(), Some(at(30)));
    assert_eq!(approval, executed());
}

#[test]
fn transition_errors_read_as_plain_indonesian() {
    assert_eq!(
        TransitionError::NotPending(ApprovalStatus::Approved).to_string(),
        "permintaan sudah disetujui dan tidak bisa diputuskan lagi"
    );
    assert_eq!(
        TransitionError::NotApproved(ApprovalStatus::Pending).to_string(),
        "permintaan berstatus menunggu, belum disetujui sehingga aksinya tidak boleh dijalankan"
    );
    assert_eq!(
        TransitionError::AlreadyExecuted.to_string(),
        "aksi permintaan ini sudah dijalankan"
    );
}
