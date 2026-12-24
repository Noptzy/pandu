#![cfg(feature = "integration")]

#[path = "common/sessions.rs"]
mod sessions;

use std::time::{Duration, Instant};

use chrono::{DateTime, SubsecRound, TimeDelta, Utc};
use pandu_domain::StorageError;
use pandu_domain::session::{Session, SessionStore};
use pandu_infrastructure::auth::session_keys::token_digest;
use pandu_infrastructure::auth::valkey_session_cache::CachedSession;
use sessions::{LIFETIME, SessionWorld, named, session_world, token};
use uuid::Uuid;

fn now() -> DateTime<Utc> {
    Utc::now().trunc_subsecs(3)
}

#[tokio::test]
async fn a_session_is_stored_in_postgres_by_digest_and_copied_to_the_cache() {
    let world = session_world().await;
    let stored = world.session(now());

    world
        .store
        .create(&token(1), &stored, LIFETIME)
        .await
        .unwrap();

    let digest = token_digest(&token(1));
    assert_eq!(world.store.find(&token(1)).await, Ok(Some(stored)));
    assert_eq!(world.sessions.find(&digest).await, Ok(Some(stored)));
    assert_eq!(
        world.cache.read(&digest).await,
        Ok(CachedSession::Live(stored))
    );
    assert_eq!(world.sessions.find(token(1).expose()).await, Ok(None));
}

#[tokio::test]
async fn a_session_missing_from_the_cache_is_read_from_postgres_and_cached_again() {
    let world = session_world().await;
    let stored = world.session(now());
    let digest = token_digest(&token(1));
    world.sessions.insert(&digest, &stored).await.unwrap();

    let found = world.store.find(&token(1)).await;

    assert_eq!(found, Ok(Some(stored)));
    assert_eq!(
        world.cache.read(&digest).await,
        Ok(CachedSession::Live(stored))
    );
    assert_eq!(world.store.find(&token(9)).await, Ok(None));
}

#[tokio::test]
async fn touching_moves_the_activity_time_in_both_places() {
    let world = session_world().await;
    let stored = world.session(now());
    world
        .store
        .create(&token(1), &stored, LIFETIME)
        .await
        .unwrap();
    let later = stored.issued_at + TimeDelta::minutes(5);

    world.store.touch(&token(1), later, LIFETIME).await.unwrap();

    let digest = token_digest(&token(1));
    let expected = stored.touched(later);
    assert_eq!(world.sessions.find(&digest).await, Ok(Some(expected)));
    assert_eq!(
        world.cache.read(&digest).await,
        Ok(CachedSession::Live(expected))
    );
}

#[tokio::test]
async fn touching_a_revoked_session_does_not_bring_it_back() {
    let world = session_world().await;
    let stored = world.session(now());
    world
        .store
        .create(&token(1), &stored, LIFETIME)
        .await
        .unwrap();
    world.store.revoke(&token(1)).await.unwrap();

    world.store.touch(&token(1), now(), LIFETIME).await.unwrap();

    assert_eq!(world.store.find(&token(1)).await, Ok(None));
}

#[tokio::test]
async fn revoking_ends_one_session_and_is_repeatable() {
    let world = session_world().await;
    let stored = world.session(now());
    for number in [1, 2] {
        world
            .store
            .create(&token(number), &stored, LIFETIME)
            .await
            .unwrap();
    }

    for number in [1, 1, 77] {
        world.store.revoke(&token(number)).await.unwrap();
    }

    assert_eq!(world.store.find(&token(1)).await, Ok(None));
    assert_eq!(world.store.find(&token(2)).await, Ok(Some(stored)));
    let forged = world.cache.read(&token_digest(&token(77))).await;
    assert_eq!(forged, Ok(CachedSession::Unknown));
}

#[tokio::test]
async fn revoking_everything_of_one_user_leaves_other_users_alone() {
    let world = session_world().await;
    let mine = world.session(now());
    let other = world.another_session(now()).await;
    for number in 1..=3 {
        world
            .store
            .create(&token(number), &mine, LIFETIME)
            .await
            .unwrap();
    }
    world
        .store
        .create(&token(4), &other, LIFETIME)
        .await
        .unwrap();

    world.store.revoke_all(mine.user_id).await.unwrap();
    world.store.revoke_all(Uuid::new_v4()).await.unwrap();

    for number in 1..=3 {
        assert_eq!(world.store.find(&token(number)).await, Ok(None), "{number}");
    }
    assert_eq!(world.store.find(&token(4)).await, Ok(Some(other)));
}

#[tokio::test]
async fn signing_in_sweeps_the_expired_sessions_of_that_user_only() {
    let world = session_world().await;
    let started = now();
    let idle = world.session(started - TimeDelta::minutes(30));
    let exhausted = Session {
        last_active_at: started,
        ..world.session(started - TimeDelta::hours(12))
    };
    let alive = world.session(started - TimeDelta::minutes(29));
    for (digest, session) in [("diam", idle), ("lama", exhausted), ("hidup", alive)] {
        let digest = token_digest(&named(digest));
        world.sessions.insert(&digest, &session).await.unwrap();
    }

    world
        .store
        .create(&token(1), &world.session(started), LIFETIME)
        .await
        .unwrap();

    let left = world.sessions.hashes_of(idle.user_id).await.unwrap();
    assert_eq!(left.len(), 2);
    assert!(left.contains(&token_digest(&named("hidup"))));
}

async fn stopped_cache() -> (SessionWorld, Session) {
    let world = session_world().await;
    let stored = world.session(now());
    world
        .store
        .create(&token(1), &stored, LIFETIME)
        .await
        .unwrap();
    world.valkey.stop().await.unwrap();
    (world, stored)
}

#[tokio::test]
async fn without_the_cache_sessions_still_work_from_postgres_and_quickly() {
    let (world, stored) = stopped_cache().await;
    let started = Instant::now();

    let found = world.store.find(&token(1)).await;
    let created = world.store.create(&token(2), &stored, LIFETIME).await;
    let touched = world.store.touch(&token(1), now(), LIFETIME).await;

    assert_eq!(found, Ok(Some(stored)));
    assert_eq!((created, touched), (Ok(()), Ok(())));
    assert!(started.elapsed() < Duration::from_secs(5));
}

#[tokio::test]
async fn a_revoke_that_cannot_reach_the_cache_is_refused_and_changes_nothing() {
    let (world, stored) = stopped_cache().await;

    let one = world.store.revoke(&token(1)).await;
    let all = world.store.revoke_all(stored.user_id).await;

    assert_eq!(one, Err(StorageError::Unavailable));
    assert_eq!(all, Err(StorageError::Unavailable));
    let kept = world.sessions.hashes_of(stored.user_id).await.unwrap();
    assert_eq!(kept.len(), 1);
}

#[tokio::test]
async fn revoking_a_session_whose_row_is_already_gone_still_clears_the_cache() {
    let world = session_world().await;
    let stored = world.session(now());
    world
        .store
        .create(&token(1), &stored, LIFETIME)
        .await
        .unwrap();
    let digest = token_digest(&token(1));
    world.sessions.delete(vec![digest.clone()]).await.unwrap();

    world.store.revoke(&token(1)).await.unwrap();

    assert_eq!(world.cache.read(&digest).await, Ok(CachedSession::Revoked));
    assert_eq!(world.store.find(&token(1)).await, Ok(None));
}
