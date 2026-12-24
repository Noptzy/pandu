use pandu_application::auth::AuthenticatedOwner;
use pandu_application::business::{
    DeleteBusinessCommand, DeleteBusinessUseCase, GetBusinessUseCase, UpdateBusinessCommand,
    UpdateBusinessUseCase,
};
use pandu_domain::user::Account;

use crate::fake_auth_ports::FakeAuthPorts;
use crate::fake_clock::FakeClock;
use crate::fake_session_store::FakeSessionStore;
use crate::fake_user_store::FakeUserStore;

#[must_use]
pub fn owner_of(account: &Account) -> AuthenticatedOwner {
    AuthenticatedOwner {
        user_id: account.user.id(),
        business_id: account.business.id(),
    }
}

#[must_use]
pub fn get_business(ports: &FakeAuthPorts) -> GetBusinessUseCase<FakeUserStore> {
    GetBusinessUseCase::new(ports.users.clone())
}

#[must_use]
pub fn update_business(ports: &FakeAuthPorts) -> UpdateBusinessUseCase<FakeUserStore, FakeClock> {
    UpdateBusinessUseCase::new(ports.users.clone(), ports.clock.clone())
}

#[must_use]
pub fn delete_business(
    ports: &FakeAuthPorts,
) -> DeleteBusinessUseCase<FakeUserStore, FakeSessionStore> {
    DeleteBusinessUseCase::new(ports.users.clone(), ports.sessions.clone())
}

#[must_use]
pub fn delete_command(confirm_name: &str) -> DeleteBusinessCommand {
    DeleteBusinessCommand {
        confirm_name: confirm_name.to_owned(),
    }
}

#[must_use]
pub fn update_command() -> UpdateBusinessCommand {
    UpdateBusinessCommand {
        name: "Kopi Senja Baru".to_owned(),
        stage: "jalan".to_owned(),
        area_id: Some(12),
        fnb_type: "kopi".to_owned(),
        customers: vec!["mahasiswa".to_owned(), "pekerja_kantor".to_owned()],
        price_range: "menengah".to_owned(),
    }
}
