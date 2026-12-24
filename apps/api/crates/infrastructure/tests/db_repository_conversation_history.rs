#![cfg(feature = "integration")]

#[path = "common/decided.rs"]
mod decided;

use decided::{moment, record, register};
use pandu_domain::approval::ApprovalRepository;
use pandu_domain::conversation::{
    AnswerMode, ConversationRepository, MapEffect, MapMode, NewTurn, PlanRow, StepStatus,
    StoredStep,
};
use pandu_domain::menu::Unit;
use pandu_infrastructure::db::repository::{
    SeaOrmApprovalRepository, SeaOrmConversationRepository,
};
use pandu_testkit::start_postgres;
use uuid::Uuid;

fn turn(conversation_id: Uuid, question: &str, at: i64) -> NewTurn {
    NewTurn {
        id: Uuid::new_v4(),
        conversation_id,
        question: question.to_owned(),
        answer: "**Coblong** paling cocok.".to_owned(),
        mode: AnswerMode::Local,
        steps: vec![StoredStep {
            title: "Membandingkan hasilnya".to_owned(),
            status: StepStatus::Done,
            detail: "Tertinggi Coblong, 54".to_owned(),
        }],
        map: None,
        production: Vec::new(),
        approvals: Vec::new(),
        created_at: moment(at),
    }
}

#[tokio::test]
async fn the_last_used_conversation_comes_first_with_its_first_question_as_title() {
    let postgres = start_postgres().await.unwrap();
    let owner = register(&postgres.connection, "rani@kopi.id").await;
    let repository = SeaOrmConversationRepository::new(postgres.connection.clone());
    let (older, newer, empty) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    for id in [older, newer, empty] {
        repository
            .create(owner.business_id, id, moment(0))
            .await
            .unwrap();
    }
    for asked in [
        turn(older, "pertama", 1),
        turn(newer, "kedua", 2),
        turn(older, "lanjutan", 3),
    ] {
        repository.append(owner.business_id, &asked).await.unwrap();
    }

    let listed = repository.latest(owner.business_id, 20).await.unwrap();

    let titles: Vec<&str> = listed.iter().map(|row| row.title.as_str()).collect();
    assert_eq!(titles, ["pertama", "kedua"]);
    assert_eq!(listed[0].updated_at, moment(3));
    assert!(listed.iter().all(|row| !row.waiting));
}

#[tokio::test]
async fn a_turn_comes_back_with_its_map_table_steps_and_approval() {
    let postgres = start_postgres().await.unwrap();
    let owner = register(&postgres.connection, "rani@kopi.id").await;
    let approval = record(owner.business_id, moment(1));
    SeaOrmApprovalRepository::new(postgres.connection.clone())
        .insert(&approval)
        .await
        .unwrap();
    let repository = SeaOrmConversationRepository::new(postgres.connection.clone());
    let id = Uuid::new_v4();
    repository
        .create(owner.business_id, id, moment(0))
        .await
        .unwrap();
    let asked = NewTurn {
        map: Some(MapEffect {
            mode: Some(MapMode::Coffee),
            select: None,
            compare: vec![3, 1],
        }),
        production: vec![PlanRow {
            name: "Es Kopi Susu".to_owned(),
            unit: Unit::Glass,
            stock: 22,
            daily_sales: 56.5,
            quantity: 40,
        }],
        approvals: vec![approval.approval.id()],
        ..turn(id, "Bandingkan", 1)
    };
    repository.append(owner.business_id, &asked).await.unwrap();

    let listed = repository.latest(owner.business_id, 20).await.unwrap();
    let turns = repository.turns(owner.business_id, id, 50).await.unwrap();

    assert!(listed[0].waiting);
    assert_eq!(turns[0].map, asked.map);
    assert_eq!(turns[0].production, asked.production);
    assert_eq!(turns[0].steps, asked.steps);
    assert_eq!(turns[0].approvals[0].approval.id(), approval.approval.id());
}

#[tokio::test]
async fn only_the_latest_turns_are_read_and_they_stay_oldest_first() {
    let postgres = start_postgres().await.unwrap();
    let owner = register(&postgres.connection, "rani@kopi.id").await;
    let repository = SeaOrmConversationRepository::new(postgres.connection.clone());
    let id = Uuid::new_v4();
    repository
        .create(owner.business_id, id, moment(0))
        .await
        .unwrap();
    for number in 1..=3 {
        let asked = turn(id, &format!("tanya {number}"), number);
        repository.append(owner.business_id, &asked).await.unwrap();
    }

    let turns = repository.turns(owner.business_id, id, 2).await.unwrap();

    let questions: Vec<&str> = turns.iter().map(|row| row.question.as_str()).collect();
    assert_eq!(questions, ["tanya 2", "tanya 3"]);
}
