use pandu_testkit::auth_world::{EMAIL, IP, login_command, register_command, rotating, world};
use pandu_testkit::{FakeTokenGenerator, SAMPLE_PASSWORD};

#[test]
fn the_world_starts_with_exactly_one_known_account() {
    let ports = world();

    let accounts = ports.users.accounts();

    assert_eq!(accounts.len(), 1);
    assert_eq!(accounts[0].user.email().as_str(), EMAIL);
}

#[test]
fn commands_carry_the_shared_address_and_password() {
    let register = register_command("budi@warung.id");
    let login = login_command(EMAIL, SAMPLE_PASSWORD);

    assert_eq!(register.client_ip, IP);
    assert_eq!(login.client_ip, IP);
    assert_eq!(register.password, SAMPLE_PASSWORD);
    assert_eq!(login.previous_sessions, Vec::new());
}

#[test]
fn a_rotating_login_remembers_the_previous_session() {
    let previous = FakeTokenGenerator::token(4);

    let command = rotating(EMAIL, previous.clone());

    assert_eq!(command.previous_sessions, vec![previous]);
}
