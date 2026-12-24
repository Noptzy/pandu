use chrono::{TimeDelta, TimeZone, Utc};
use pandu_domain::ports::Clock;
use pandu_testkit::FakeClock;

#[test]
fn starts_at_a_fixed_morning_so_tests_are_repeatable() {
    let expected = Utc.with_ymd_and_hms(2026, 12, 18, 9, 0, 0).unwrap();

    assert_eq!(FakeClock::default().now(), expected);
    assert_eq!(FakeClock::default().now(), FakeClock::default().now());
}

#[test]
fn advances_by_any_amount_including_backwards() {
    let clock = FakeClock::default();
    let start = clock.now();

    clock.advance(TimeDelta::seconds(90));
    assert_eq!(clock.now(), start + TimeDelta::seconds(90));
    clock.advance(TimeDelta::seconds(-120));
    assert_eq!(clock.now(), start - TimeDelta::seconds(30));
}

#[test]
fn can_be_set_to_an_exact_time() {
    let clock = FakeClock::default();
    let target = Utc.with_ymd_and_hms(2027, 1, 6, 23, 59, 59).unwrap();

    clock.set(target);

    assert_eq!(clock.now(), target);
}

#[test]
fn clones_share_one_time() {
    let clock = FakeClock::default();
    let copy = clock.clone();

    clock.advance(TimeDelta::hours(1));

    assert_eq!(copy.now(), clock.now());
}
