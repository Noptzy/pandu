use chrono::{DateTime, Utc};
use pandu_domain::approval::{Actor, Approval, ApprovalAction};
use pandu_domain::area::Profile;
use uuid::Uuid;

pub fn id(value: u128) -> Uuid {
    Uuid::from_u128(value)
}

pub fn at(seconds: i64) -> DateTime<Utc> {
    DateTime::from_timestamp(seconds, 0).expect("valid timestamp")
}

pub fn owner() -> Actor {
    Actor {
        user_id: id(1),
        business_id: id(100),
    }
}

pub fn pending() -> Approval {
    let action = ApprovalAction::SaveWatchlist {
        area_id: 3,
        profile: Profile::Eatery,
    };
    Approval::request(id(50), owner().business_id, action, at(10)).expect("valid request")
}

pub fn approved() -> Approval {
    let mut approval = pending();
    approval.approve(owner(), at(20)).expect("approve");
    approval
}

pub fn rejected() -> Approval {
    let mut approval = pending();
    approval.reject(owner(), at(20)).expect("reject");
    approval
}

pub fn executed() -> Approval {
    let mut approval = approved();
    approval.mark_executed(at(30)).expect("execute");
    approval
}
