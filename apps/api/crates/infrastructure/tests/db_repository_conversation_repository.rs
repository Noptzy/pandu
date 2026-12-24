#![cfg(feature = "integration")]

#[path = "common/account.rs"]
mod account;

use account::{postgres, register};
use pandu_domain::conversation::{
    AnswerMode, ConversationRepository, NewTurn, StepStatus, StoredStep,
};
use pandu_infrastructure::db::repository::SeaOrmConversationRepository;
use pandu_testkit::kitchen_world::moment;
use uuid::Uuid;

fn turn(conversation_id: Uuid, number: i64, steps: usize) -> NewTurn {
    NewTurn {
        id: Uuid::new_v4(),
        conversation_id,
        question: format!("tanya {number}"),
        answer: format!("jawab {number}"),
        mode: AnswerMode::Local,
        steps: (0..steps)
            .map(|index| StoredStep {
                title: format!("langkah {index}"),
                status: StepStatus::Done,
                detail: String::new(),
            })
            .collect(),
        map: None,
        production: Vec::new(),
        approvals: Vec::new(),
        created_at: moment(number),
    }
}

#[tokio::test]
async fn turns_come_back_oldest_first_and_only_the_latest_ones() {
    let postgres = postgres().await;
    let business = register(&postgres, "rani@kopi.id").await;
    let repository = SeaOrmConversationRepository::new(postgres.connection.clone());
    let conversation = Uuid::new_v4();
    repository
        .create(business, conversation, moment(0))
        .await
        .unwrap();
    for number in 1..=3 {
        let steps = usize::try_from(number - 1).unwrap();
        repository
            .append(business, &turn(conversation, number, steps))
            .await
            .unwrap();
    }

    let recent = repository.recent(business, conversation, 2).await.unwrap();

    let questions: Vec<&str> = recent.iter().map(|past| past.question.as_str()).collect();
    assert_eq!(questions, ["tanya 2", "tanya 3"]);
}

#[tokio::test]
async fn another_business_sees_nothing() {
    let postgres = postgres().await;
    let mine = register(&postgres, "rani@kopi.id").await;
    let theirs = register(&postgres, "budi@kopi.id").await;
    let repository = SeaOrmConversationRepository::new(postgres.connection.clone());
    let conversation = Uuid::new_v4();
    repository
        .create(mine, conversation, moment(0))
        .await
        .unwrap();
    repository
        .append(mine, &turn(conversation, 1, 1))
        .await
        .unwrap();

    assert_eq!(repository.exists(theirs, conversation).await, Ok(false));
    assert_eq!(repository.recent(theirs, conversation, 6).await, Ok(vec![]));
    assert_eq!(repository.latest(theirs, 20).await, Ok(vec![]));
    assert_eq!(repository.turns(theirs, conversation, 50).await, Ok(vec![]));
    assert_eq!(repository.exists(mine, conversation).await, Ok(true));
}

#[tokio::test]
async fn a_turn_for_an_unknown_conversation_is_refused() {
    let postgres = postgres().await;
    let repository = SeaOrmConversationRepository::new(postgres.connection.clone());

    let refused = repository
        .append(Uuid::new_v4(), &turn(Uuid::new_v4(), 1, 1))
        .await;

    assert!(refused.is_err());
}
