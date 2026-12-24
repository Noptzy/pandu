use std::time::Duration;

use pandu_domain::ports::PREVIEW_TTL;

#[test]
fn a_preview_lives_for_fifteen_minutes() {
    assert_eq!(PREVIEW_TTL, Duration::from_mins(15));
}
