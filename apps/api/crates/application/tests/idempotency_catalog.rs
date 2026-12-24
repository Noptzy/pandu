use chrono::TimeDelta;
use pandu_application::idempotency::{
    ANSWER_LIFETIME, CLAIM_LEASE, IdempotencyCatalog, IdempotencyError, IdempotencyUseCases, Turn,
};
use pandu_domain::StorageError;
use pandu_domain::ports::{KeptAnswer, RequestTicket};
use pandu_testkit::{FakeClock, FakeIdempotencyStore, fake_auth_ports};
use uuid::Uuid;

struct World {
    catalog: IdempotencyUseCases<FakeIdempotencyStore, FakeClock>,
    store: FakeIdempotencyStore,
    clock: FakeClock,
}

fn world() -> World {
    let store = FakeIdempotencyStore::default();
    let clock = fake_auth_ports().clock;
    World {
        catalog: IdempotencyUseCases::new(store.clone(), clock.clone()),
        store,
        clock,
    }
}

fn ticket(business: u128, hash: &str) -> RequestTicket {
    RequestTicket {
        business_id: Uuid::from_u128(business),
        key: Uuid::from_u128(77),
        request_hash: hash.to_owned(),
    }
}

fn answer() -> KeptAnswer {
    KeptAnswer {
        status: 201,
        content_type: Some("application/json".to_owned()),
        body: b"{}".to_vec(),
    }
}

const SECOND: TimeDelta = TimeDelta::seconds(1);

#[tokio::test]
async fn the_first_request_runs_and_its_repeat_gets_the_same_answer() {
    let world = world();
    let ticket = ticket(1, "sama");

    let first = world.catalog.begin(&ticket).await;
    world.catalog.finish(&ticket, &answer()).await.unwrap();
    let repeat = world.catalog.begin(&ticket).await;

    assert_eq!(first, Ok(Turn::First));
    assert_eq!(repeat, Ok(Turn::Repeated(answer())));
}

#[tokio::test]
async fn a_repeat_while_the_first_still_runs_is_refused_until_the_lease_ends() {
    let world = world();
    let ticket = ticket(1, "sama");
    world.catalog.begin(&ticket).await.unwrap();

    let at_once = world.catalog.begin(&ticket).await;
    world.clock.advance(CLAIM_LEASE - SECOND);
    let almost = world.catalog.begin(&ticket).await;
    world.clock.advance(SECOND);
    let abandoned = world.catalog.begin(&ticket).await;

    assert_eq!(at_once, Err(IdempotencyError::StillRunning));
    assert_eq!(almost, Err(IdempotencyError::StillRunning));
    assert_eq!(abandoned, Ok(Turn::First));
}

#[tokio::test]
async fn an_answer_is_remembered_for_exactly_a_day() {
    let world = world();
    let ticket = ticket(1, "sama");
    world.catalog.begin(&ticket).await.unwrap();
    world.catalog.finish(&ticket, &answer()).await.unwrap();

    world.clock.advance(ANSWER_LIFETIME - SECOND);
    let almost = world.catalog.begin(&ticket).await;
    world.clock.advance(SECOND);
    let after = world.catalog.begin(&ticket).await;

    assert_eq!(almost, Ok(Turn::Repeated(answer())));
    assert_eq!(after, Ok(Turn::First));
}

#[tokio::test]
async fn one_key_for_two_different_requests_is_refused_running_or_answered() {
    let world = world();
    world.catalog.begin(&ticket(1, "lama")).await.unwrap();

    let running = world.catalog.begin(&ticket(1, "baru")).await;
    world
        .catalog
        .finish(&ticket(1, "lama"), &answer())
        .await
        .unwrap();
    let answered = world.catalog.begin(&ticket(1, "baru")).await;

    assert_eq!(running, Err(IdempotencyError::KeyReused));
    assert_eq!(answered, Err(IdempotencyError::KeyReused));
}

#[tokio::test]
async fn two_businesses_may_use_the_same_key() {
    let world = world();
    world.catalog.begin(&ticket(1, "sama")).await.unwrap();

    assert_eq!(
        world.catalog.begin(&ticket(2, "sama")).await,
        Ok(Turn::First)
    );
}

#[tokio::test]
async fn giving_up_frees_the_key_but_never_forgets_an_answer() {
    let world = world();
    let ticket = ticket(1, "sama");
    world.catalog.begin(&ticket).await.unwrap();
    world.catalog.give_up(&ticket).await.unwrap();

    let again = world.catalog.begin(&ticket).await;
    world.catalog.finish(&ticket, &answer()).await.unwrap();
    world.catalog.give_up(&ticket).await.unwrap();

    assert_eq!(again, Ok(Turn::First));
    assert_eq!(
        world.catalog.begin(&ticket).await,
        Ok(Turn::Repeated(answer()))
    );
}

#[tokio::test]
async fn an_unreachable_store_is_reported_by_every_step() {
    let world = world();
    let ticket = ticket(1, "sama");
    let outage = Err(IdempotencyError::Infrastructure(StorageError::Unavailable));

    world.store.fail_next_with(StorageError::Unavailable);
    assert_eq!(
        world.catalog.begin(&ticket).await,
        Err(IdempotencyError::Infrastructure(StorageError::Unavailable))
    );
    world.store.fail_next_with(StorageError::Unavailable);
    assert_eq!(world.catalog.finish(&ticket, &answer()).await, outage);
    world.store.fail_next_with(StorageError::Unavailable);
    assert_eq!(world.catalog.give_up(&ticket).await, outage);
}
