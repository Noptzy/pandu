use pandu_application::business::{
    BusinessCatalog, BusinessError, BusinessUseCases, UpdateBusinessCommand,
};
use pandu_domain::user::Account;
use pandu_testkit::business_world::{owner_of, update_command};
use pandu_testkit::{
    FakeAuthPorts, FakeClock, FakeSessionStore, FakeUserStore, fake_auth_ports, sample_account,
};

type Catalog = BusinessUseCases<FakeUserStore, FakeClock, FakeSessionStore>;

fn world() -> (Catalog, Account) {
    let account = sample_account("rani@kopi.id", "Kopi Senja");
    let ports = fake_auth_ports();
    let ports = FakeAuthPorts {
        users: ports.users.with_account(account.clone()),
        ..ports
    };
    (
        BusinessUseCases::new(ports.users, ports.clock, ports.sessions),
        account,
    )
}

#[tokio::test]
async fn reads_and_saves_through_the_trait() {
    let (catalog, account) = world();
    let dynamic: &dyn BusinessCatalog = &catalog;
    let owner = owner_of(&account);

    let before = dynamic.get(&owner).await.unwrap();
    let after = dynamic.update(&owner, update_command()).await.unwrap();
    let again = dynamic.get(&owner).await.unwrap();

    assert!(!before.onboarded);
    assert!(after.onboarded);
    assert_eq!(again, after);
}

#[tokio::test]
async fn invalid_answers_come_back_as_invalid_input_and_change_nothing() {
    let (catalog, account) = world();
    let owner = owner_of(&account);

    let result = catalog
        .update(
            &owner,
            UpdateBusinessCommand {
                name: String::new(),
                ..update_command()
            },
        )
        .await;

    assert!(matches!(result, Err(BusinessError::InvalidInput(_))));
    assert_eq!(catalog.get(&owner).await.unwrap().name, "Kopi Senja");
}
