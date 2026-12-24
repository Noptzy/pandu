use pandu_application::auth::{AuthError, AuthenticatedOwner};
use pandu_domain::StorageError;
use pandu_testkit::auth_world::{EMAIL, current_user, world};
use uuid::Uuid;

fn owner_of(ports: &pandu_testkit::FakeAuthPorts) -> AuthenticatedOwner {
    let account = ports.users.accounts().remove(0);
    AuthenticatedOwner {
        user_id: account.user.id(),
        business_id: account.business.id(),
    }
}

#[tokio::test]
async fn returns_the_user_the_business_and_the_onboarding_state() {
    let ports = world();

    let current = current_user(&ports)
        .execute(&owner_of(&ports))
        .await
        .unwrap();

    assert_eq!(current.name, "Rani Lestari");
    assert_eq!(current.first_name, "Rani");
    assert_eq!(current.email, EMAIL);
    assert_eq!(current.business.name, "Kopi Senja");
    assert!(!current.onboarded());
}

#[tokio::test]
async fn a_user_that_no_longer_exists_is_unauthenticated() {
    let ports = world();
    let owner = AuthenticatedOwner {
        user_id: Uuid::new_v4(),
        business_id: Uuid::new_v4(),
    };

    let result = current_user(&ports).execute(&owner).await;

    assert_eq!(result, Err(AuthError::Unauthenticated));
}

#[tokio::test]
async fn a_session_bound_to_another_business_is_forbidden() {
    let ports = world();
    let owner = AuthenticatedOwner {
        business_id: Uuid::new_v4(),
        ..owner_of(&ports)
    };

    let result = current_user(&ports).execute(&owner).await;

    assert_eq!(result, Err(AuthError::Forbidden));
}

#[tokio::test]
async fn a_user_store_that_is_down_is_unavailable() {
    let ports = world();
    ports.users.fail_next_read_with(StorageError::Unavailable);

    let result = current_user(&ports).execute(&owner_of(&ports)).await;

    assert_eq!(
        result,
        Err(AuthError::Infrastructure(StorageError::Unavailable))
    );
}
