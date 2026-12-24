#![cfg(feature = "integration")]

use chrono::{SubsecRound, Utc};
use pandu_domain::user::UserRepository;
use pandu_infrastructure::db::entities::{business, session};
use pandu_infrastructure::db::repository::SeaOrmUserRepository;
use pandu_testkit::{sample_account, start_postgres};
use sea_orm::{ActiveModelTrait, ActiveValue::Set, EntityTrait};

#[tokio::test]
async fn a_row_reads_back_with_its_business_and_a_short_digest_is_refused() {
    let postgres = start_postgres().await.unwrap();
    let account = sample_account("rani@kopi.id", "Kopi Senja");
    SeaOrmUserRepository::new(postgres.connection.clone())
        .register(&account)
        .await
        .unwrap();
    let at = Utc::now().trunc_subsecs(3).fixed_offset();
    let row = |token_hash: String| session::ActiveModel {
        token_hash: Set(token_hash),
        user_id: Set(account.user.id()),
        issued_at: Set(at),
        last_active_at: Set(at),
    };

    let saved = row("a".repeat(64))
        .insert(&postgres.connection)
        .await
        .unwrap();
    let found = session::Entity::find_by_id("a".repeat(64))
        .find_also_related(business::Entity)
        .one(&postgres.connection)
        .await
        .unwrap()
        .unwrap();
    let refused = row("pendek".to_owned()).insert(&postgres.connection).await;

    assert_eq!(found.0, saved);
    assert_eq!(found.1.unwrap().id, account.business.id());
    assert!(refused.is_err());
}
