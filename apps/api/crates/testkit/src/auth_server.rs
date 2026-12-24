use std::sync::Arc;

use axum_test::TestServer;
use chrono::TimeDelta;
use pandu_application::assistant::AssistantCatalog;
use pandu_domain::area::Profile;
use pandu_domain::ports::Clock;
use pandu_domain::session::{Session, SessionToken};
use pandu_domain::user::Account;
use pandu_presentation::build_router;

use crate::area_records::thirty_area_records;
use crate::assistant_world::assistant_world;
use crate::decision_seed::seeded_decisions;
use crate::decision_world::DecisionPorts;
use crate::fake_area_repository::FakeAreaRepository;
use crate::fake_area_shape_repository::FakeAreaShapeRepository;
use crate::fake_auth_ports::{FakeAuthPorts, fake_auth_ports};
use crate::fake_map_point_repository::FakeMapPointRepository;
use crate::fake_model::FakeModel;
use crate::fake_recovery_ports::FakeRecoveryPorts;
use crate::fake_services::FakeServices;
use crate::fake_token_generator::FakeTokenGenerator;
use crate::kitchen_seed::seeded_kitchen;
use crate::kitchen_world::KitchenPorts;
use crate::map_fixtures::{sample_map_points, thirty_square_shapes};
use crate::sample_accounts::{SAMPLE_PASSWORD, sample_account};

pub use crate::fake_services::ORIGIN;

pub const OWNER_EMAIL: &str = "rani@kopisenja.id";
pub const OTHER_EMAIL: &str = "budi@warung.id";
pub const PASSWORD: &str = SAMPLE_PASSWORD;

pub struct AuthFixture {
    pub server: TestServer,
    pub ports: FakeAuthPorts,
    pub recovery: FakeRecoveryPorts,
    pub owner: Account,
    pub other: Account,
    pub decisions: DecisionPorts,
    pub kitchen: KitchenPorts,
}

fn local_assistant(decisions: &DecisionPorts) -> Arc<dyn AssistantCatalog> {
    let mut world = assistant_world(FakeModel::unconfigured());
    world.ports = DecisionPorts {
        areas: world.ports.areas,
        ..decisions.clone()
    };
    Arc::new(world.catalog())
}

fn seed_session(ports: &FakeAuthPorts, number: usize, account: &Account, age: TimeDelta) {
    let issued = ports.clock.now() - age;
    let session = Session::start(account.user.id(), account.business.id(), issued);
    ports.sessions.seed(
        &FakeTokenGenerator::token(number),
        session,
        std::time::Duration::from_mins(30),
    );
}

#[must_use]
pub fn auth_fixture() -> AuthFixture {
    fixture_with(true, false)
}

#[must_use]
pub fn assistant_fixture() -> AuthFixture {
    fixture_with(true, true)
}

#[must_use]
pub fn insecure_fixture() -> AuthFixture {
    fixture_with(false, false)
}

fn fixture_with(cookie_secure: bool, assisted: bool) -> AuthFixture {
    let owner = sample_account(OWNER_EMAIL, "Kopi Senja");
    let other = sample_account(OTHER_EMAIL, "Warung Budi");
    let ports = fake_auth_ports();
    let ports = FakeAuthPorts {
        users: ports
            .users
            .with_account(owner.clone())
            .with_account(other.clone()),
        ..ports
    };
    seed_session(&ports, 101, &owner, TimeDelta::minutes(1));
    seed_session(&ports, 102, &other, TimeDelta::minutes(1));
    seed_session(&ports, 103, &owner, TimeDelta::hours(13));
    let kitchen = seeded_kitchen(&owner, ports.clock.clone());
    let decisions = DecisionPorts {
        kitchen: kitchen.clone(),
        ..seeded_decisions(&owner)
    };
    let services = FakeServices {
        expose_docs: true,
        cookie_secure,
        areas: FakeAreaRepository::default()
            .with_records(Profile::Coffee, thirty_area_records())
            .with_records(Profile::Eatery, thirty_area_records()),
        points: FakeMapPointRepository::default().with_points(sample_map_points()),
        shapes: FakeAreaShapeRepository::default().with_shapes(thirty_square_shapes()),
        decisions: decisions.clone(),
        ..FakeServices::signed_in_with(ports.clone())
    };
    let mut use_cases = services.use_cases();
    if assisted {
        use_cases.assistant = local_assistant(&decisions);
    }
    let state = services.state_of(use_cases);
    AuthFixture {
        server: TestServer::new(build_router(state)),
        ports,
        recovery: services.recovery,
        owner,
        other,
        decisions,
        kitchen,
    }
}

#[must_use]
pub fn cookie_of(number: usize) -> String {
    format!(
        "pandu_session={}",
        FakeTokenGenerator::token(number).expose()
    )
}

#[must_use]
pub fn owner_cookie() -> String {
    cookie_of(101)
}

#[must_use]
pub fn other_cookie() -> String {
    cookie_of(102)
}

#[must_use]
pub fn expired_cookie() -> String {
    cookie_of(103)
}

#[must_use]
pub fn forged_cookie() -> String {
    cookie_of(999)
}

#[must_use]
pub fn malformed_cookie() -> String {
    "pandu_session=bukan-token".to_owned()
}

#[must_use]
pub fn token_in(set_cookie: &str) -> SessionToken {
    let value = set_cookie
        .strip_prefix("pandu_session=")
        .and_then(|rest| rest.split(';').next())
        .expect("a session cookie");
    SessionToken::parse(value).expect("a well formed token")
}
