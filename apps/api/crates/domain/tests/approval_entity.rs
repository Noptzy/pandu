use chrono::{DateTime, NaiveDate, Utc};
use pandu_domain::approval::{
    ActionError, Approval, ApprovalAction, ApprovalState, ApprovalStatus, Decision, ProductionLine,
};
use pandu_domain::area::Profile;
use uuid::Uuid;

fn id(value: u128) -> Uuid {
    Uuid::from_u128(value)
}

fn at(seconds: i64) -> DateTime<Utc> {
    DateTime::from_timestamp(seconds, 0).expect("valid timestamp")
}

fn watchlist() -> ApprovalAction {
    ApprovalAction::SaveWatchlist {
        area_id: 7,
        profile: Profile::Coffee,
    }
}

fn plan(quantities: &[u32]) -> ApprovalAction {
    ApprovalAction::SaveProductionPlan {
        plan_date: NaiveDate::from_ymd_opt(2026, 12, 19).expect("valid date"),
        lines: quantities
            .iter()
            .zip(1u128..)
            .map(|(quantity, number)| ProductionLine {
                menu_item_id: id(number),
                quantity: *quantity,
            })
            .collect(),
    }
}

fn decision() -> Decision {
    Decision {
        decided_by: id(5),
        decided_at: at(200),
    }
}

#[test]
fn a_new_request_is_pending_and_carries_everything_it_was_given() {
    let approval = Approval::request(id(1), id(2), watchlist(), at(100)).expect("valid request");

    assert_eq!(approval.id(), id(1));
    assert_eq!(approval.business_id(), id(2));
    assert_eq!(approval.action(), &watchlist());
    assert_eq!(approval.requested_at(), at(100));
    assert_eq!(approval.status(), ApprovalStatus::Pending);
    assert_eq!(approval.state(), &ApprovalState::Pending);
}

#[test]
fn a_pending_request_has_no_decision_and_no_execution() {
    let approval = Approval::request(id(1), id(2), watchlist(), at(100)).expect("valid request");

    assert_eq!(approval.state().decision(), None);
    assert_eq!(approval.state().executed_at(), None);
}

#[test]
fn every_gated_action_can_be_requested() {
    let duplicates = ApprovalAction::DeleteDuplicateSales {
        sale_ids: vec![id(9), id(10)],
    };
    for action in [watchlist(), plan(&[1]), plan(&[1, u32::MAX]), duplicates] {
        let approval = Approval::request(id(1), id(2), action.clone(), at(0)).expect("valid");
        assert_eq!(approval.action(), &action);
    }
}

#[test]
fn an_invalid_action_is_refused_before_any_request_exists() {
    let no_sales = ApprovalAction::DeleteDuplicateSales { sale_ids: vec![] };
    let cases = [
        (plan(&[]), ActionError::EmptyPlan),
        (plan(&[0]), ActionError::ZeroQuantity),
        (plan(&[5, 0, 2]), ActionError::ZeroQuantity),
        (no_sales, ActionError::NoSalesSelected),
    ];
    for (action, expected) in cases {
        let error = Approval::request(id(1), id(2), action, at(0)).expect_err("invalid");
        assert_eq!(error, expected);
    }
}

#[test]
fn restore_keeps_a_stored_approval_untouched() {
    let state = ApprovalState::Approved {
        decision: decision(),
        executed_at: Some(at(300)),
    };
    let approval = Approval::restore(id(1), id(2), watchlist(), at(100), state.clone());

    assert_eq!(approval.state(), &state);
    assert_eq!(approval.status(), ApprovalStatus::Approved);
    assert_eq!(approval.state().decision(), Some(decision()));
    assert_eq!(approval.state().executed_at(), Some(at(300)));
}

#[test]
fn a_rejected_state_has_a_decision_but_never_an_execution() {
    let state = ApprovalState::Rejected {
        decision: decision(),
    };

    assert_eq!(state.status(), ApprovalStatus::Rejected);
    assert_eq!(state.decision(), Some(decision()));
    assert_eq!(state.executed_at(), None);
}

#[test]
fn an_approved_state_that_was_not_executed_has_no_execution_time() {
    let state = ApprovalState::Approved {
        decision: decision(),
        executed_at: None,
    };

    assert_eq!(state.status(), ApprovalStatus::Approved);
    assert_eq!(state.decision(), Some(decision()));
    assert_eq!(state.executed_at(), None);
}
