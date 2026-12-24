use pandu_application::auth::{
    AuthCatalog, AuthError, AuthUseCases, LoginCommand, RegisterCommand,
};
use pandu_domain::session::SessionToken;
use pandu_domain::user::Account;
use pandu_testkit::business_world::owner_of;
use pandu_testkit::{
    FakeAuthPorts, FakeClock, FakeLoginLockout, FakePasswordHasher, FakeRateLimiter,
    FakeSessionStore, FakeTokenGenerator, FakeUserStore, SAMPLE_PASSWORD, fake_auth_ports,
    sample_account,
};
use uuid::Uuid;

type Catalog = AuthUseCases<
    FakeUserStore,
    FakePasswordHasher,
    FakeSessionStore,
    FakeRateLimiter,
    FakeLoginLockout,
    FakeTokenGenerator,
    FakeClock,
>;

fn catalog() -> (Catalog, FakeAuthPorts, Account) {
    let account = sample_account("rani@kopi.id", "Kopi Senja");
    let ports = fake_auth_ports();
    let ports = FakeAuthPorts {
        users: ports.users.with_account(account.clone()),
        ..ports
    };
    (AuthUseCases::new(ports.clone()), ports, account)
}

#[tokio::test]
async fn registers_signs_in_and_resolves_the_same_session_through_the_trait() {
    let (catalog, _ports, _account) = catalog();
    let dynamic: &dyn AuthCatalog = &catalog;

    let created = dynamic
        .register(RegisterCommand {
            name: "Budi Santoso".to_owned(),
            email: "budi@warung.id".to_owned(),
            password: SAMPLE_PASSWORD.to_owned(),
            business_name: "Warung Budi".to_owned(),
            client_ip: "203.0.113.7".to_owned(),
        })
        .await
        .unwrap();
    let owner = dynamic.authenticate(&created.token).await.unwrap();
    let current = dynamic.current_user(&owner).await.unwrap();

    assert_eq!(current.email, "budi@warung.id");
    assert_eq!(owner.user_id, created.current.id);
}

#[tokio::test]
async fn login_then_logout_ends_the_session() {
    let (catalog, ports, _account) = catalog();

    let signed_in = catalog
        .login(LoginCommand {
            email: "rani@kopi.id".to_owned(),
            password: SAMPLE_PASSWORD.to_owned(),
            client_ip: "203.0.113.7".to_owned(),
            previous_sessions: Vec::new(),
        })
        .await
        .unwrap();
    catalog.logout(Some(&signed_in.token)).await.unwrap();

    assert_eq!(
        catalog.authenticate(&signed_in.token).await,
        Err(AuthError::Unauthenticated)
    );
    assert_eq!(ports.sessions.count(), 0);
}

#[tokio::test]
async fn unknown_tokens_and_users_are_unauthenticated() {
    let (catalog, _ports, account) = catalog();
    let stranger = pandu_application::auth::AuthenticatedOwner {
        user_id: Uuid::new_v4(),
        business_id: Uuid::new_v4(),
    };

    assert_eq!(
        catalog
            .authenticate(&SessionToken::parse(&"x".repeat(43)).unwrap())
            .await,
        Err(AuthError::Unauthenticated)
    );
    assert_eq!(
        catalog.current_user(&stranger).await,
        Err(AuthError::Unauthenticated)
    );
    assert!(catalog.current_user(&owner_of(&account)).await.is_ok());
}
