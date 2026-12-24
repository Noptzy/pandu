use pandu_testkit::business_world::{owner_of, update_command};
use pandu_testkit::sample_account;

#[test]
fn the_owner_is_the_user_and_the_business_of_the_account() {
    let account = sample_account("rani@kopi.id", "Kopi Senja");

    let owner = owner_of(&account);

    assert_eq!(owner.user_id, account.user.id());
    assert_eq!(owner.business_id, account.business.id());
}

#[test]
fn the_sample_command_answers_every_question() {
    let command = update_command();

    assert_eq!(command.stage, "jalan");
    assert!(command.area_id.is_some());
    assert_eq!(command.customers.len(), 2);
}

#[tokio::test]
async fn the_delete_helpers_share_state_with_the_ports() {
    use pandu_testkit::business_world::{delete_business, delete_command};
    use pandu_testkit::fake_auth_ports;

    let account = sample_account("rani@kopi.id", "Kopi Senja");
    let ports = fake_auth_ports();
    let _ = ports.users.clone().with_account(account.clone());

    let outcome = delete_business(&ports)
        .execute(&owner_of(&account), delete_command("Kopi Senja"))
        .await;

    assert_eq!(outcome, Ok(()));
    assert_eq!(ports.users.accounts().len(), 0);
}

#[test]
fn the_delete_command_carries_the_typed_name_untouched() {
    use pandu_testkit::business_world::delete_command;

    assert_eq!(delete_command("  Kopi  ").confirm_name, "  Kopi  ");
}
