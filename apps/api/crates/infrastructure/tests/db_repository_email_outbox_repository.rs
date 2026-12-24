#![cfg(feature = "integration")]

use std::collections::HashSet;

use chrono::{DateTime, SubsecRound, TimeDelta, Utc};
use pandu_domain::StorageError;
use pandu_domain::ports::{EmailOutbox, EmailRequest};
use pandu_infrastructure::db::entities::email_outbox;
use pandu_infrastructure::db::repository::SeaOrmEmailOutbox;
use pandu_testkit::{TestPostgres, start_postgres};
use sea_orm::{ActiveModelTrait, ActiveValue::Set, EntityTrait, PaginatorTrait};
use serde_json::json;
use uuid::Uuid;

const LEASE: TimeDelta = TimeDelta::minutes(2);

async fn world() -> (TestPostgres, SeaOrmEmailOutbox, DateTime<Utc>) {
    let postgres = start_postgres().await.unwrap();
    let outbox = SeaOrmEmailOutbox::new(postgres.connection.clone());
    (postgres, outbox, Utc::now().trunc_subsecs(3))
}

fn request() -> EmailRequest {
    EmailRequest::PasswordChanged {
        user_id: Uuid::from_u128(5),
    }
}

#[tokio::test]
async fn a_claimed_request_stays_hidden_until_its_lease_ends() {
    let (_postgres, outbox, now) = world().await;
    let id = Uuid::now_v7();
    outbox.enqueue(id, &request(), now).await.unwrap();

    let first = outbox.claim(now, now + LEASE).await.unwrap().unwrap();
    let hidden = outbox.claim(now, now + LEASE).await.unwrap();
    let again = outbox.claim(now + LEASE, now + LEASE * 2).await.unwrap();

    assert_eq!((first.id, first.attempts), (id, 1));
    assert_eq!(first.request, request());
    assert_eq!(hidden, None);
    assert_eq!(again.unwrap().attempts, 2);
}

#[tokio::test]
async fn the_request_that_has_waited_longest_comes_first() {
    let (_postgres, outbox, now) = world().await;
    let (late, early) = (Uuid::now_v7(), Uuid::now_v7());
    outbox.enqueue(late, &request(), now).await.unwrap();
    outbox
        .enqueue(early, &request(), now - TimeDelta::minutes(1))
        .await
        .unwrap();

    let first = outbox.claim(now, now + LEASE).await.unwrap().unwrap();

    assert_eq!(first.id, early);
}

#[tokio::test]
async fn postponed_requests_wait_and_removed_ones_are_gone() {
    let (_postgres, outbox, now) = world().await;
    let (waiting, done) = (Uuid::now_v7(), Uuid::now_v7());
    outbox.enqueue(waiting, &request(), now).await.unwrap();
    outbox.enqueue(done, &request(), now).await.unwrap();

    outbox.postpone(waiting, now + LEASE).await.unwrap();
    outbox.remove(done).await.unwrap();
    outbox.remove(done).await.unwrap();

    assert_eq!(outbox.claim(now, now + LEASE).await.unwrap(), None);
    let later = outbox.claim(now + LEASE, now + LEASE * 2).await.unwrap();
    assert_eq!(later.unwrap().id, waiting);
}

#[tokio::test]
async fn many_workers_never_claim_the_same_request() {
    let (_postgres, outbox, now) = world().await;
    for _ in 0..12 {
        outbox
            .enqueue(Uuid::now_v7(), &request(), now)
            .await
            .unwrap();
    }

    let mut workers = Vec::new();
    for _ in 0..4 {
        let outbox = outbox.clone();
        workers.push(tokio::spawn(async move {
            let mut claimed = Vec::new();
            while let Some(queued) = outbox.claim(now, now + LEASE).await.unwrap() {
                claimed.push(queued.id);
            }
            claimed
        }));
    }
    let mut claimed = Vec::new();
    for worker in workers {
        claimed.extend(worker.await.unwrap());
    }

    let distinct: HashSet<Uuid> = claimed.iter().copied().collect();
    assert_eq!(claimed.len(), distinct.len());
    assert_eq!(distinct.len(), 12);
}

#[tokio::test]
async fn an_unreadable_request_is_reported_once_and_then_out_of_the_way() {
    let (postgres, outbox, now) = world().await;
    email_outbox::ActiveModel {
        id: Set(Uuid::now_v7()),
        payload: Set(json!({ "kind": "entah" })),
        attempts: Set(0),
        available_at: Set(now.fixed_offset()),
        created_at: Set(now.fixed_offset()),
    }
    .insert(&postgres.connection)
    .await
    .unwrap();

    let reported = outbox.claim(now, now + LEASE).await;

    assert!(matches!(reported, Err(StorageError::Corrupt(_))));
    assert_eq!(outbox.claim(now, now + LEASE).await, Ok(None));
    let left = email_outbox::Entity::find()
        .count(&postgres.connection)
        .await
        .unwrap();
    assert_eq!(left, 0);
}
