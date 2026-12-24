use pandu_migration::Migrator;
use sea_orm_migration::MigratorTrait;

use crate::support::{BUSINESS, count, run, with_owner};

const CONVERSATION: &str = "00000000-0000-0000-0000-0000000000c1";
const TURN: &str = "00000000-0000-0000-0000-0000000000d1";

#[tokio::test]
async fn an_old_turn_survives_down_and_up_and_simply_has_no_evidence() {
    let postgres = with_owner().await;
    run(
        &postgres,
        &format!(
            "INSERT INTO assistant_conversation (id, business_id, created_at, updated_at) VALUES ('{CONVERSATION}', '{BUSINESS}', now(), now());
            INSERT INTO assistant_turn (id, conversation_id, question, answer, mode, created_at) VALUES ('{TURN}', '{CONVERSATION}', 'tanya', 'jawab', 'local', now())"
        ),
    )
    .await
    .expect("a turn");

    Migrator::down(&postgres.admin, Some(1))
        .await
        .expect("down succeeds");
    Migrator::up(&postgres.admin, None)
        .await
        .expect("up succeeds again");

    let empty = "assistant_turn WHERE map IS NULL AND production IS NULL";
    assert_eq!(count(&postgres, empty).await, 1);
}

#[tokio::test]
async fn a_link_to_a_missing_approval_is_refused() {
    let postgres = with_owner().await;

    let refused = run(
        &postgres,
        &format!(
            "INSERT INTO assistant_turn_approval (turn_id, approval_id) VALUES ('{TURN}', '{TURN}')"
        ),
    )
    .await;

    assert!(refused.is_err());
}
