use std::time::Duration;

use chrono::{DateTime, TimeDelta, TimeZone, Utc};
use pandu_domain::session::{Session, SessionToken};
use uuid::Uuid;

fn start() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 18, 9, 0, 0).unwrap()
}

fn session() -> Session {
    Session::start(Uuid::new_v4(), Uuid::new_v4(), start())
}

#[test]
fn tokens_must_be_exactly_forty_three_url_safe_characters() {
    assert!(SessionToken::parse(&"a".repeat(43)).is_some());
    assert!(SessionToken::parse(&format!("{}-_x", "Z9".repeat(20))).is_some());
    for raw in [
        String::new(),
        "a".repeat(42),
        "a".repeat(44),
        format!("{}+", "a".repeat(42)),
        format!("{}/", "a".repeat(42)),
        format!("{}=", "a".repeat(42)),
        format!("{} ", "a".repeat(42)),
        format!("{}\n", "a".repeat(42)),
        format!("{}é", "a".repeat(41)),
        "🍜".repeat(10),
    ] {
        assert!(SessionToken::parse(&raw).is_none(), "{raw:?}");
    }
}

#[test]
fn a_token_never_shows_itself_in_debug_output() {
    let token = SessionToken::parse(&"s".repeat(43)).unwrap();

    assert!(!format!("{token:?}").contains("sss"));
    assert_eq!(token.expose(), "s".repeat(43));
}

#[test]
fn a_new_session_starts_active_and_unexpired() {
    let session = session();

    assert_eq!(session.issued_at, session.last_active_at);
    assert!(!session.is_expired(start()));
    assert!(!session.needs_touch(start()));
}

#[test]
fn idle_expiry_is_exactly_thirty_minutes_after_the_last_activity() {
    let session = session();

    assert!(!session.is_expired(start() + TimeDelta::seconds(30 * 60 - 1)));
    assert!(session.is_expired(start() + TimeDelta::minutes(30)));
    assert!(session.is_expired(start() + TimeDelta::minutes(31)));
}

#[test]
fn absolute_expiry_is_twelve_hours_after_issue_whatever_the_activity() {
    let session = session();
    let active = Session {
        last_active_at: start() + TimeDelta::hours(12) - TimeDelta::seconds(1),
        ..session
    };

    assert!(!active.is_expired(start() + TimeDelta::hours(12) - TimeDelta::seconds(1)));
    assert!(active.is_expired(start() + TimeDelta::hours(12)));
}

#[test]
fn a_clock_that_runs_backwards_never_expires_or_touches() {
    let session = session();
    let earlier = start() - TimeDelta::hours(5);

    assert!(!session.is_expired(earlier));
    assert!(!session.needs_touch(earlier));
}

#[test]
fn activity_is_worth_recording_after_a_full_minute() {
    let session = session();

    assert!(!session.needs_touch(start() + TimeDelta::seconds(59)));
    assert!(session.needs_touch(start() + TimeDelta::seconds(60)));
}

#[test]
fn touching_moves_the_activity_time_and_keeps_the_issue_time() {
    let later = start() + TimeDelta::minutes(10);

    let touched = session().touched(later);

    assert_eq!(touched.last_active_at, later);
    assert_eq!(touched.issued_at, start());
}

#[test]
fn the_lifetime_is_thirty_minutes_unless_the_absolute_limit_is_closer() {
    let session = session();

    assert_eq!(session.time_to_live(start()), Duration::from_mins(30));
    assert_eq!(
        session.time_to_live(start() + TimeDelta::hours(11)),
        Duration::from_mins(30)
    );
    assert_eq!(
        session.time_to_live(start() + TimeDelta::hours(11) + TimeDelta::minutes(45)),
        Duration::from_mins(15)
    );
    assert_eq!(
        session.time_to_live(start() + TimeDelta::hours(12)),
        Duration::ZERO
    );
    assert_eq!(
        session.time_to_live(start() + TimeDelta::hours(20)),
        Duration::ZERO
    );
}
