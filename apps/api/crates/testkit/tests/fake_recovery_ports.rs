use pandu_domain::ports::Clock;
use pandu_testkit::{fake_auth_ports, fake_recovery_ports};

#[test]
fn shares_the_auth_fakes_so_both_sides_see_the_same_world() {
    let auth = fake_auth_ports();
    let recovery = fake_recovery_ports(&auth);

    auth.clock.advance(chrono::TimeDelta::hours(1));
    let _ = auth
        .users
        .clone()
        .with_account(pandu_testkit::sample_account("rani@kopi.id", "Kopi Senja"));

    assert_eq!(recovery.clock.now(), auth.clock.now());
    assert_eq!(recovery.users.accounts().len(), 1);
}

#[test]
fn the_reset_store_and_the_mailer_are_new_for_every_call() {
    let auth = fake_auth_ports();
    let first = fake_recovery_ports(&auth);
    let second = fake_recovery_ports(&auth);

    first
        .mailer
        .fail_always_with(pandu_domain::ports::EmailError::Rejected);

    assert_eq!(second.mailer.attempts(), 0);
    assert_eq!(first.resets.rows_for(uuid::Uuid::new_v4()), 0);
}
