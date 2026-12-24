use chrono::{TimeDelta, Utc};
use pandu_domain::ports::Clock;
use pandu_infrastructure::auth::SystemClock;

#[test]
fn tells_the_current_time_in_utc() {
    let before = Utc::now();

    let now = SystemClock.now();

    assert!(now >= before);
    assert!(now - before < TimeDelta::seconds(5));
}

#[test]
fn time_never_runs_backwards_between_two_reads() {
    let first = SystemClock.now();
    let second = SystemClock.now();

    assert!(second >= first);
}
