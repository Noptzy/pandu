#![cfg(feature = "integration")]

#[path = "common/account.rs"]
mod account;

use account::{postgres, register};
use chrono::{DateTime, SubsecRound, TimeDelta, Utc};
use pandu_domain::ports::{IdempotencyStore, KeptAnswer, KeptRequest, RequestTicket, StaleBefore};
use pandu_infrastructure::db::repository::SeaOrmIdempotencyStore;
use pandu_testkit::TestPostgres;
use uuid::Uuid;

struct World {
    postgres: TestPostgres,
    store: SeaOrmIdempotencyStore,
    ticket: RequestTicket,
    now: DateTime<Utc>,
}

async fn world() -> World {
    let postgres = postgres().await;
    let business_id = register(&postgres, "rani@kopi.id").await;
    World {
        store: SeaOrmIdempotencyStore::new(postgres.connection.clone()),
        postgres,
        ticket: RequestTicket {
            business_id,
            key: Uuid::new_v4(),
            request_hash: "a".repeat(64),
        },
        now: Utc::now().trunc_subsecs(3),
    }
}

fn stale(now: DateTime<Utc>) -> StaleBefore {
    StaleBefore {
        answered: now - TimeDelta::hours(24),
        unanswered: now - TimeDelta::minutes(2),
    }
}

impl World {
    async fn claim_at(&self, at: DateTime<Utc>) -> Option<KeptRequest> {
        self.store.claim(&self.ticket, at, stale(at)).await.unwrap()
    }
}

fn answer() -> KeptAnswer {
    KeptAnswer {
        status: 201,
        content_type: Some("application/json".to_owned()),
        body: vec![0, 159, 146, 150],
    }
}

#[tokio::test]
async fn a_claim_and_its_answer_read_back_unchanged() {
    let world = world().await;

    let first = world.claim_at(world.now).await;
    let running = world.claim_at(world.now).await;
    world
        .store
        .keep_answer(&world.ticket, &answer())
        .await
        .unwrap();
    let answered = world.claim_at(world.now).await;

    let kept = |answer| {
        Some(KeptRequest {
            request_hash: world.ticket.request_hash.clone(),
            answer,
        })
    };
    assert_eq!(first, None);
    assert_eq!(running, kept(None));
    assert_eq!(answered, kept(Some(answer())));
}

#[tokio::test]
async fn abandoned_claims_and_day_old_answers_make_room() {
    let world = world().await;
    world.claim_at(world.now).await;

    let lease_over = world.now + TimeDelta::minutes(2);
    assert_eq!(world.claim_at(lease_over).await, None);

    world
        .store
        .keep_answer(&world.ticket, &answer())
        .await
        .unwrap();
    let same_day = world.now + TimeDelta::hours(23);
    assert!(world.claim_at(same_day).await.is_some());
    let next_day = lease_over + TimeDelta::hours(24);
    assert_eq!(world.claim_at(next_day).await, None);
}

#[tokio::test]
async fn releasing_frees_a_running_claim_but_keeps_an_answer() {
    let world = world().await;
    world.claim_at(world.now).await;
    world.store.release(&world.ticket).await.unwrap();

    assert_eq!(world.claim_at(world.now).await, None);
    world
        .store
        .keep_answer(&world.ticket, &answer())
        .await
        .unwrap();
    world.store.release(&world.ticket).await.unwrap();

    let kept = world.claim_at(world.now).await.unwrap();
    assert_eq!(kept.answer, Some(answer()));
}

#[tokio::test]
async fn simultaneous_claims_have_exactly_one_winner() {
    let world = world().await;

    let mut callers = Vec::new();
    for _ in 0..8 {
        let (store, ticket, now) = (world.store.clone(), world.ticket.clone(), world.now);
        callers.push(tokio::spawn(async move {
            store.claim(&ticket, now, stale(now)).await.unwrap()
        }));
    }
    let mut winners = 0;
    for caller in callers {
        winners += u32::from(caller.await.unwrap().is_none());
    }

    assert_eq!(winners, 1);
}

#[tokio::test]
async fn the_same_key_of_another_business_is_free() {
    let world = world().await;
    world.claim_at(world.now).await;
    let other = RequestTicket {
        business_id: register(&world.postgres, "budi@warung.id").await,
        ..world.ticket.clone()
    };

    let claimed = world.store.claim(&other, world.now, stale(world.now)).await;

    assert_eq!(claimed, Ok(None));
}
