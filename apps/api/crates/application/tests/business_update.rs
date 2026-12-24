use pandu_application::auth::AuthenticatedOwner;
use pandu_application::business::{BusinessError, InvalidAnswer};
use pandu_domain::StorageError;
use pandu_domain::business::{BusinessStage, BusinessWriteError, FnbType};
use pandu_domain::ports::Clock;
use pandu_domain::user::Account;
use pandu_testkit::business_world::{owner_of, update_business, update_command};
use pandu_testkit::{FakeAuthPorts, fake_auth_ports, sample_account};
use uuid::Uuid;

fn world_with(accounts: &[&Account]) -> FakeAuthPorts {
    let ports = fake_auth_ports();
    let users = accounts.iter().fold(ports.users.clone(), |users, account| {
        users.with_account((*account).clone())
    });
    FakeAuthPorts { users, ..ports }
}

#[tokio::test]
async fn saves_the_name_and_answers_and_marks_the_business_onboarded() {
    let account = sample_account("rani@kopi.id", "Kopi Senja");
    let ports = world_with(&[&account]);

    let view = update_business(&ports)
        .execute(&owner_of(&account), update_command())
        .await
        .unwrap();

    assert_eq!(view.name, "Kopi Senja Baru");
    assert_eq!(view.stage, Some(BusinessStage::Operating));
    assert_eq!(view.area_id, Some(12));
    assert_eq!(view.fnb_type, Some(FnbType::CoffeeShop));
    assert!(view.onboarded);
    let stored = &ports.users.accounts()[0].business;
    assert_eq!(stored.name().as_str(), "Kopi Senja Baru");
    assert_eq!(stored.updated_at(), ports.clock.now());
    assert!(stored.has_completed_welcome());
}

#[tokio::test]
async fn only_the_owners_own_business_changes() {
    let mine = sample_account("rani@kopi.id", "Kopi Senja");
    let theirs = sample_account("budi@warung.id", "Warung Budi");
    let ports = world_with(&[&mine, &theirs]);

    update_business(&ports)
        .execute(&owner_of(&mine), update_command())
        .await
        .unwrap();

    let accounts = ports.users.accounts();
    assert_eq!(accounts[0].business.name().as_str(), "Kopi Senja Baru");
    assert_eq!(accounts[1].business, theirs.business);
}

#[tokio::test]
async fn changing_from_operating_back_to_planning_clears_the_area() {
    let account = sample_account("rani@kopi.id", "Kopi Senja");
    let ports = world_with(&[&account]);
    update_business(&ports)
        .execute(&owner_of(&account), update_command())
        .await
        .unwrap();
    let mut command = update_command();
    command.stage = "baru".to_owned();
    command.area_id = None;

    let view = update_business(&ports)
        .execute(&owner_of(&account), command)
        .await
        .unwrap();

    assert_eq!(view.area_id, None);
    assert!(view.onboarded);
}

#[tokio::test]
async fn invalid_answers_change_nothing() {
    let account = sample_account("rani@kopi.id", "Kopi Senja");
    let ports = world_with(&[&account]);
    let mut command = update_command();
    command.fnb_type = "alien".to_owned();

    let result = update_business(&ports)
        .execute(&owner_of(&account), command)
        .await;

    assert!(matches!(result, Err(BusinessError::InvalidInput(_))));
    assert_eq!(ports.users.accounts()[0].business, account.business);
}

#[tokio::test]
async fn an_area_the_store_does_not_know_is_an_invalid_answer() {
    let account = sample_account("rani@kopi.id", "Kopi Senja");
    let ports = world_with(&[&account]);
    let ports = FakeAuthPorts {
        users: ports.users.with_known_areas((1..=30).collect()),
        ..ports
    };
    let mut command = update_command();
    command.area_id = Some(31);

    let result = update_business(&ports)
        .execute(&owner_of(&account), command)
        .await;

    assert_eq!(
        result,
        Err(BusinessError::InvalidInput(vec![
            InvalidAnswer::UnknownArea
        ]))
    );
    assert_eq!(ports.users.accounts()[0].business, account.business);
}

#[tokio::test]
async fn a_missing_or_foreign_business_is_not_updated() {
    let account = sample_account("rani@kopi.id", "Kopi Senja");
    let ports = world_with(&[&account]);
    let stranger = AuthenticatedOwner {
        user_id: Uuid::new_v4(),
        business_id: Uuid::new_v4(),
    };
    let misbound = AuthenticatedOwner {
        business_id: Uuid::new_v4(),
        ..owner_of(&account)
    };

    let missing = update_business(&ports)
        .execute(&stranger, update_command())
        .await;
    let foreign = update_business(&ports)
        .execute(&misbound, update_command())
        .await;

    assert_eq!(missing, Err(BusinessError::NotFound));
    assert_eq!(foreign, Err(BusinessError::Forbidden));
    assert_eq!(ports.users.accounts()[0].business, account.business);
}

#[tokio::test]
async fn store_failures_are_reported_without_changing_anything() {
    let account = sample_account("rani@kopi.id", "Kopi Senja");
    for (read, write) in [
        (Some(StorageError::Unavailable), None),
        (
            None,
            Some(BusinessWriteError::Storage(StorageError::Unavailable)),
        ),
        (None, Some(BusinessWriteError::Missing)),
    ] {
        let ports = world_with(&[&account]);
        if let Some(error) = read.clone() {
            ports.users.fail_next_read_with(error);
        }
        if let Some(error) = write.clone() {
            ports.users.fail_next_update_with(error);
        }

        let result = update_business(&ports)
            .execute(&owner_of(&account), update_command())
            .await;

        assert!(result.is_err(), "{read:?} {write:?}");
        assert_eq!(ports.users.accounts()[0].business, account.business);
    }
}
