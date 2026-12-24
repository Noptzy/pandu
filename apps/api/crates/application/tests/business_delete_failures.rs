use pandu_application::auth::AuthenticatedOwner;
use pandu_application::business::BusinessError;
use pandu_domain::StorageError;
use pandu_domain::business::BusinessWriteError;
use pandu_domain::session::Session;
use pandu_domain::user::Account;
use pandu_testkit::business_world::{delete_business, delete_command, owner_of};
use pandu_testkit::{FakeAuthPorts, FakeTokenGenerator, fake_auth_ports, sample_account};
use uuid::Uuid;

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
async fn an_unknown_owner_gets_not_found() {
    let (ports, ..) = world();
    let stranger = AuthenticatedOwner {
        user_id: Uuid::new_v4(),
        business_id: Uuid::new_v4(),
    };

    let result = delete_business(&ports)
        .execute(&stranger, delete_command("Kopi Senja"))
        .await;

    assert_eq!(result, Err(BusinessError::NotFound));
}

#[tokio::test]
async fn a_failing_read_surfaces_as_an_infrastructure_error() {
    let (ports, mine, _) = world();
    ports.users.fail_next_read_with(StorageError::Unavailable);

    let result = delete_business(&ports)
        .execute(&owner_of(&mine), delete_command("Kopi Senja"))
        .await;

    assert_eq!(
        result,
        Err(BusinessError::Infrastructure(StorageError::Unavailable))
    );
    assert_eq!(ports.users.accounts().len(), 2);
}

#[tokio::test]
async fn a_failing_delete_keeps_the_data_and_the_sessions() {
    let (ports, mine, _) = world();
    sign_in(&ports, &mine, 1);
    ports
        .users
        .fail_next_delete_with(BusinessWriteError::Storage(StorageError::Unavailable));

    let result = delete_business(&ports)
        .execute(&owner_of(&mine), delete_command("Kopi Senja"))
        .await;

    assert_eq!(
        result,
        Err(BusinessError::Infrastructure(StorageError::Unavailable))
    );
    assert_eq!(ports.users.accounts().len(), 2);
    assert_eq!(ports.sessions.count(), 1);
}

#[tokio::test]
async fn a_business_that_vanished_during_the_delete_is_not_found() {
    let (ports, mine, _) = world();
    ports
        .users
        .fail_next_delete_with(BusinessWriteError::Missing);

    let result = delete_business(&ports)
        .execute(&owner_of(&mine), delete_command("Kopi Senja"))
        .await;

    assert_eq!(result, Err(BusinessError::NotFound));
}

#[tokio::test]
async fn sessions_that_cannot_be_revoked_do_not_undo_a_finished_delete() {
    let (ports, mine, _) = world();
    ports.sessions.fail_with(StorageError::Unavailable);

    let result = delete_business(&ports)
        .execute(&owner_of(&mine), delete_command("Kopi Senja"))
        .await;

    assert_eq!(result, Ok(()));
    assert_eq!(ports.users.accounts().len(), 1);
}
