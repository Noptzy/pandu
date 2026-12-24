use pandu_application::auth::AuthenticatedOwner;
use pandu_application::business::BusinessError;
use pandu_domain::session::Session;
use pandu_domain::user::Account;
use pandu_testkit::business_world::{delete_business, delete_command, owner_of};
use pandu_testkit::{FakeAuthPorts, FakeTokenGenerator, fake_auth_ports, sample_account};

fn world() -> (FakeAuthPorts, Account, Account) {
    let mine = sample_account("rani@kopi.id", "Kopi Senja");
    let theirs = sample_account("budi@warung.id", "Warung Budi");
    let ports = fake_auth_ports();
    let ports = FakeAuthPorts {
        users: ports
            .users
            .with_account(mine.clone())
            .with_account(theirs.clone()),
        ..ports
    };
    (ports, mine, theirs)
}

fn sign_in(ports: &FakeAuthPorts, account: &Account, number: usize) {
    let session = Session::start(
        account.user.id(),
        account.business.id(),
        pandu_domain::ports::Clock::now(&ports.clock),
    );
    ports.sessions.seed(
        &FakeTokenGenerator::token(number),
        session,
        std::time::Duration::from_mins(30),
    );
}

#[tokio::test]
async fn deletes_the_business_and_the_account_of_the_owner_only() {
    let (ports, mine, theirs) = world();

    delete_business(&ports)
        .execute(&owner_of(&mine), delete_command("Kopi Senja"))
        .await
        .unwrap();

    let remaining = ports.users.accounts();
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0], theirs);
}

#[tokio::test]
async fn revokes_every_session_of_the_deleted_owner_and_keeps_the_others() {
    let (ports, mine, theirs) = world();
    sign_in(&ports, &mine, 1);
    sign_in(&ports, &mine, 2);
    sign_in(&ports, &theirs, 3);

    delete_business(&ports)
        .execute(&owner_of(&mine), delete_command("Kopi Senja"))
        .await
        .unwrap();

    assert_eq!(ports.sessions.count(), 1);
    assert!(ports.sessions.get(&FakeTokenGenerator::token(3)).is_some());
}

#[tokio::test]
async fn the_name_is_compared_after_trimming_and_exactly() {
    let (ports, mine, _) = world();
    let owner = owner_of(&mine);

    for typed in [
        "kopi senja",
        "KOPI SENJA",
        "Kopi  Senja",
        "Kopi",
        "",
        "   ",
        "Kopi Senja!",
    ] {
        let result = delete_business(&ports)
            .execute(&owner, delete_command(typed))
            .await;
        assert_eq!(result, Err(BusinessError::ConfirmMismatch), "{typed:?}");
    }
    assert_eq!(ports.users.accounts().len(), 2);

    delete_business(&ports)
        .execute(&owner, delete_command("  \tKopi Senja \n "))
        .await
        .unwrap();
    assert_eq!(ports.users.accounts().len(), 1);
}

#[tokio::test]
async fn names_with_unicode_and_emoji_are_matched_character_for_character() {
    let account = sample_account("rani@kopi.id", "Kedai Ñandú ☕ 🍜");
    let ports = FakeAuthPorts {
        users: fake_auth_ports().users.with_account(account.clone()),
        ..fake_auth_ports()
    };
    let owner = owner_of(&account);

    let wrong = delete_business(&ports)
        .execute(&owner, delete_command("Kedai Nandu ☕ 🍜"))
        .await;
    let right = delete_business(&ports)
        .execute(&owner, delete_command("Kedai Ñandú ☕ 🍜"))
        .await;

    assert_eq!(wrong, Err(BusinessError::ConfirmMismatch));
    assert_eq!(right, Ok(()));
    assert_eq!(ports.users.accounts().len(), 0);
}

#[tokio::test]
async fn a_wrong_name_deletes_nothing_and_keeps_the_sessions() {
    let (ports, mine, _) = world();
    sign_in(&ports, &mine, 1);

    let result = delete_business(&ports)
        .execute(&owner_of(&mine), delete_command("Warung Budi"))
        .await;

    assert_eq!(result, Err(BusinessError::ConfirmMismatch));
    assert_eq!(ports.users.accounts().len(), 2);
    assert_eq!(ports.sessions.count(), 1);
}

#[tokio::test]
async fn deleting_twice_the_second_time_finds_no_business() {
    let (ports, mine, _) = world();
    let owner = owner_of(&mine);
    delete_business(&ports)
        .execute(&owner, delete_command("Kopi Senja"))
        .await
        .unwrap();

    let again = delete_business(&ports)
        .execute(&owner, delete_command("Kopi Senja"))
        .await;

    assert_eq!(again, Err(BusinessError::NotFound));
    assert_eq!(ports.users.accounts().len(), 1);
}

#[tokio::test]
async fn another_owners_business_id_in_the_session_is_forbidden_and_untouched() {
    let (ports, mine, theirs) = world();
    let crossed = AuthenticatedOwner {
        user_id: mine.user.id(),
        business_id: theirs.business.id(),
    };

    let result = delete_business(&ports)
        .execute(&crossed, delete_command("Kopi Senja"))
        .await;

    assert_eq!(result, Err(BusinessError::Forbidden));
    assert_eq!(ports.users.accounts().len(), 2);
}
