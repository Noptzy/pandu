use std::time::Duration;

use pandu_application::auth::limits::{
    FAILURE_MEMORY, LOCKOUT_DELAYS, LOCKOUT_THRESHOLD, LOGIN_PER_EMAIL, LOGIN_PER_IP,
    REGISTER_PER_IP,
};
use pandu_application::auth::lock_duration;

#[test]
fn fewer_than_five_failures_never_lock() {
    for failures in 0..LOCKOUT_THRESHOLD {
        assert_eq!(lock_duration(failures), None, "{failures}");
    }
}

#[test]
fn the_delay_steps_from_one_to_five_to_fifteen_minutes() {
    assert_eq!(lock_duration(5), Some(Duration::from_mins(1)));
    assert_eq!(lock_duration(6), Some(Duration::from_mins(5)));
    assert_eq!(lock_duration(7), Some(Duration::from_mins(15)));
}

#[test]
fn the_delay_never_grows_past_fifteen_minutes_so_a_lock_is_never_permanent() {
    for failures in [8, 9, 50, 1_000_000, u32::MAX] {
        assert_eq!(lock_duration(failures), Some(Duration::from_mins(15)));
    }
    assert_eq!(LOCKOUT_DELAYS.last(), Some(&Duration::from_mins(15)));
}

#[test]
fn rate_limits_are_distinct_buckets_with_sane_windows() {
    let buckets = [LOGIN_PER_IP, LOGIN_PER_EMAIL, REGISTER_PER_IP];

    for limit in buckets {
        assert!(limit.max_hits > 0);
        assert!(limit.window >= Duration::from_mins(1));
        assert!(limit.window <= Duration::from_hours(1));
    }
    assert_ne!(buckets[0].bucket, buckets[1].bucket);
    assert_ne!(buckets[1].bucket, buckets[2].bucket);
    assert!(FAILURE_MEMORY > LOCKOUT_DELAYS[2]);
}

#[test]
fn recovery_limits_are_hourly_distinct_buckets_and_the_link_lives_thirty_minutes() {
    use pandu_application::auth::limits::{
        FORGOT_PER_EMAIL, FORGOT_PER_IP, RESET_PER_IP, RESET_TOKEN_LIFETIME,
    };

    let limits = [FORGOT_PER_IP, FORGOT_PER_EMAIL, RESET_PER_IP];
    for limit in limits {
        assert_eq!(limit.window, Duration::from_hours(1));
        assert!(limit.max_hits > 0);
    }
    assert_eq!(FORGOT_PER_EMAIL.max_hits, 5);
    assert_eq!(FORGOT_PER_IP.max_hits, 10);
    assert_ne!(limits[0].bucket, limits[1].bucket);
    assert_ne!(limits[1].bucket, limits[2].bucket);
    assert_ne!(limits[0].bucket, limits[2].bucket);
    assert_eq!(RESET_TOKEN_LIFETIME.num_minutes(), 30);
}
