use std::time::Duration;

use pandu_application::assistant::limits::{
    HISTORY_TURNS, MESSAGE_MAX_CHARS, OWNER_LIMIT, VISITOR_LIMIT,
};

#[test]
fn visitors_get_a_smaller_allowance_in_their_own_bucket() {
    assert_ne!(VISITOR_LIMIT.bucket, OWNER_LIMIT.bucket);
    const { assert!(VISITOR_LIMIT.max_hits < OWNER_LIMIT.max_hits) }
    assert_eq!(VISITOR_LIMIT.window, Duration::from_mins(5));
    assert_eq!(OWNER_LIMIT.window, Duration::from_mins(5));
}

#[test]
fn bounds_match_the_contract() {
    assert_eq!(MESSAGE_MAX_CHARS, 500);
    const { assert!(HISTORY_TURNS <= 10) }
}
