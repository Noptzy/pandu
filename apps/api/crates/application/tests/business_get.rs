use pandu_application::auth::AuthenticatedOwner;
use pandu_application::business::BusinessError;
use pandu_domain::StorageError;
use pandu_testkit::business_world::{get_business, owner_of};
use pandu_testkit::{fake_auth_ports, sample_account};
use uuid::Uuid;

#[tokio::test]
async fn returns_the_business_of_the_owner_only() {
    let mine = sample_account("rani@kopi.id", "Kopi Senja");
    let theirs = sample_account("budi@warung.id", "Warung Budi");
    let ports = fake_auth_ports();
    let ports = pandu_testkit::FakeAuthPorts {
        users: ports
            .users
            .with_account(mine.clone())
            .with_account(theirs.clone()),
        ..ports
    };

    let view = get_business(&ports)
        .execute(&owner_of(&mine))
        .await
        .unwrap();
    let other = get_business(&ports)
        .execute(&owner_of(&theirs))
        .await
        .unwrap();

    assert_eq!(view.name, "Kopi Senja");
    assert_eq!(other.name, "Warung Budi");
}

#[tokio::test]
async fn an_owner_without_a_business_gets_not_found() {
    let ports = fake_auth_ports();
    let owner = AuthenticatedOwner {
        user_id: Uuid::new_v4(),
        business_id: Uuid::new_v4(),
    };

    let result = get_business(&ports).execute(&owner).await;

    assert_eq!(result, Err(BusinessError::NotFound));
}

#[tokio::test]
async fn a_session_pointing_at_another_business_is_forbidden() {
    let account = sample_account("rani@kopi.id", "Kopi Senja");
    let ports = fake_auth_ports();
    let ports = pandu_testkit::FakeAuthPorts {
        users: ports.users.with_account(account.clone()),
        ..ports
    };
    let owner = AuthenticatedOwner {
        business_id: Uuid::new_v4(),
        ..owner_of(&account)
    };

    let result = get_business(&ports).execute(&owner).await;

    assert_eq!(result, Err(BusinessError::Forbidden));
}

#[tokio::test]
async fn a_store_that_is_down_is_unavailable() {
    let account = sample_account("rani@kopi.id", "Kopi Senja");
    let ports = fake_auth_ports();
    ports.users.fail_next_read_with(StorageError::Unavailable);

    let result = get_business(&ports).execute(&owner_of(&account)).await;

    assert_eq!(
        result,
        Err(BusinessError::Infrastructure(StorageError::Unavailable))
    );
}
