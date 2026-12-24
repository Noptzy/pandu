mod approval_support;

use approval_support::{approved, at, executed, id, owner, pending, rejected};
use pandu_domain::approval::{Actor, ApprovalStatus, TransitionError};

fn stranger() -> Actor {
    Actor {
        user_id: owner().user_id,
        business_id: id(101),
    }
}

#[test]
fn a_decider_from_another_business_can_neither_approve_nor_reject() {
    let mut approval = pending();

    assert_eq!(
        approval.approve(stranger(), at(20)),
        Err(TransitionError::ForeignBusiness)
    );
    assert_eq!(
        approval.reject(stranger(), at(20)),
        Err(TransitionError::ForeignBusiness)
    );
    assert_eq!(approval, pending());
}

#[test]
fn a_foreign_decider_learns_nothing_about_an_already_decided_request() {
    for mut approval in [approved(), rejected(), executed()] {
        assert_eq!(
            approval.approve(stranger(), at(99)),
            Err(TransitionError::ForeignBusiness)
        );
        assert_eq!(
            approval.reject(stranger(), at(99)),
            Err(TransitionError::ForeignBusiness)
        );
    }
}

#[test]
fn a_refused_foreign_attempt_leaves_the_request_open_for_the_real_owner() {
    let mut approval = pending();
    approval
        .approve(stranger(), at(15))
        .expect_err("foreign business");

    approval.approve(owner(), at(20)).expect("owner approves");

    assert_eq!(approval, approved());
    assert_eq!(approval.status(), ApprovalStatus::Approved);
}

#[test]
fn the_same_user_id_in_another_business_is_still_a_stranger() {
    assert_eq!(stranger().user_id, owner().user_id);
    assert_ne!(stranger().business_id, owner().business_id);
    assert_eq!(
        pending().approve(stranger(), at(20)),
        Err(TransitionError::ForeignBusiness)
    );
}

#[test]
fn the_foreign_business_error_reads_as_plain_indonesian() {
    assert_eq!(
        TransitionError::ForeignBusiness.to_string(),
        "pengambil keputusan bukan bagian dari usaha pemilik permintaan ini"
    );
}
