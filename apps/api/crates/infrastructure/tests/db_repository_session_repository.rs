#![cfg(feature = "integration")]

#[path = "common/account.rs"]
mod account;

use account::{postgres, register};
use chrono::{DateTime, SubsecRound, TimeDelta, Utc};
use pandu_domain::session::Session;
use pandu_infrastructure::db::entities::business;
use pandu_infrastructure::db::repository::SeaOrmSessionRepository;
use pandu_testkit::TestPostgres;
use sea_orm::EntityTrait;

async fn world() -> (TestPostgres, SeaOrmSessionRepository, Session) {
    let postgres = postgres().await;
    let business_id = register(&postgres, "rani@kopi.id").await;
    let owner = business::Entity::find_by_id(business_id)
        .one(&postgres.connection)
        .await
        .unwrap()
        .unwrap();
    let sessions = SeaOrmSessionRepository::new(postgres.connection.clone());
    let started = Session::start(owner.owner_id, business_id, now());
    (postgres, sessions, started)
}

fn now() -> DateTime<Utc> {
    Utc::now().trunc_subsecs(3)
}

fn hash(fill: char) -> String {
    fill.to_string().repeat(64)
}

#[tokio::test]
async fn a_session_reads_back_is_touched_and_deleted() {
    let (_postgres, sessions, started) = world().await;
    sessions.insert(&hash('a'), &started).await.unwrap();
    let later = started.issued_at + TimeDelta::minutes(3);

    let stored = sessions.find(&hash('a')).await;
    sessions.touch(&hash('a'), later).await.unwrap();
    let touched = sessions.find(&hash('a')).await;
    sessions.delete(vec![hash('a')]).await.unwrap();

    assert_eq!(stored, Ok(Some(started)));
    assert_eq!(touched, Ok(Some(started.touched(later))));
    assert_eq!(sessions.find(&hash('a')).await, Ok(None));
}

#[tokio::test]
async fn unknown_digests_are_neither_found_nor_an_error_to_touch_or_delete() {
    let (_postgres, sessions, _) = world().await;

    assert_eq!(sessions.find(&hash('b')).await, Ok(None));
    assert_eq!(sessions.touch(&hash('b'), now()).await, Ok(()));
    assert_eq!(sessions.delete(vec![hash('b')]).await, Ok(()));
    assert_eq!(sessions.delete(Vec::new()).await, Ok(()));
}

#[tokio::test]
async fn expiry_is_exact_to_the_limit() {
    let (_postgres, sessions, started) = world().await;
    sessions.insert(&hash('a'), &started).await.unwrap();
    let idle_end = started.issued_at + TimeDelta::minutes(30);
    let user = started.user_id;

    sessions
        .delete_expired(user, idle_end - TimeDelta::seconds(1))
        .await
        .unwrap();
    assert_eq!(sessions.hashes_of(user).await.unwrap(), [hash('a')]);
    sessions.delete_expired(user, idle_end).await.unwrap();
    assert_eq!(sessions.hashes_of(user).await, Ok(Vec::new()));
}
