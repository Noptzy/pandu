use pandu_domain::ports::Clock;
use pandu_testkit::fake_auth_ports;

#[test]
fn every_call_builds_a_separate_set_of_fakes() {
    let first = fake_auth_ports();
    let second = fake_auth_ports();

    first.clock.advance(chrono::TimeDelta::hours(1));

    assert_ne!(first.clock.now(), second.clock.now());
}

#[test]
fn a_clone_shares_the_same_fakes() {
    let ports = fake_auth_ports();
    let copy = ports.clone();

    ports.clock.advance(chrono::TimeDelta::hours(1));

    assert_eq!(copy.clock.now(), ports.clock.now());
}
