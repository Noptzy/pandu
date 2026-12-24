use pandu_application::approval::{ActionExecutor, ActionFailure};
use pandu_domain::StorageError;
use pandu_domain::approval::{Actor, ApprovalAction};
use pandu_domain::area::Profile;
use pandu_domain::watchlist::SavedBy;
use pandu_testkit::decision_world::{decision_ports, executors, save_watchlist};
use pandu_testkit::{FakeUnit, thirty_area_records};
use uuid::Uuid;

const ACTOR: Actor = Actor {
    user_id: Uuid::from_u128(1),
    business_id: Uuid::from_u128(2),
};

#[tokio::test]
async fn the_description_names_the_area_the_business_type_and_the_score() {
    let ports = decision_ports();
    let executor = executors(&ports).save_watchlist;
    let action = ApprovalAction::SaveWatchlist {
        area_id: 3,
        profile: Profile::Eatery,
    };

    let summary = ActionExecutor::<FakeUnit>::describe(&executor, Uuid::nil(), &action)
        .await
        .unwrap();

    let name = &thirty_area_records()[2].name;
    assert_eq!(summary.title, format!("Simpan {name} ke daftar incaran"));
    assert!(summary.description.contains("warung makan"));
    let labels: Vec<&str> = summary.details.iter().map(|d| d.label.as_str()).collect();
    assert!(labels.starts_with(&["Area", "Jenis usaha", "Skor", "Peringkat", "Penilaian"]));
    assert!(summary.details[2].value.ends_with(" dari 100"));
}

#[tokio::test]
async fn nothing_is_written_until_the_unit_commits() {
    let ports = decision_ports();
    let executor = executors(&ports).save_watchlist;
    let mut unit = FakeUnit::default();

    executor
        .execute(&mut unit, ACTOR, &save_watchlist(3))
        .await
        .unwrap();
    assert_eq!(ports.watchlist.items().len(), 0);
    unit.commit();

    let items = ports.watchlist.items();
    assert_eq!(items[0].saved_by, SavedBy::Assistant);
    assert_eq!(items[0].note, None);
}

#[tokio::test]
async fn an_area_already_saved_stays_a_single_item() {
    let ports = decision_ports();
    let executor = executors(&ports).save_watchlist;

    for _ in 0..2 {
        let mut unit = FakeUnit::default();
        executor
            .execute(&mut unit, ACTOR, &save_watchlist(3))
            .await
            .unwrap();
        unit.commit();
    }

    assert_eq!(ports.watchlist.items().len(), 1);
}

#[tokio::test]
async fn an_area_outside_the_smallint_range_is_unknown() {
    let ports = decision_ports();
    let executor = executors(&ports).save_watchlist;

    let outcome = executor
        .execute(&mut FakeUnit::default(), ACTOR, &save_watchlist(70_000))
        .await;

    assert_eq!(outcome.unwrap_err(), ActionFailure::UnknownArea(70_000));
}

#[tokio::test]
async fn other_actions_are_not_accepted() {
    let ports = decision_ports();
    let executor = executors(&ports).save_watchlist;
    let action = ApprovalAction::DeleteDuplicateSales {
        sale_ids: vec![Uuid::nil()],
    };

    let outcome = executor
        .execute(&mut FakeUnit::default(), ACTOR, &action)
        .await;

    assert_eq!(
        outcome.unwrap_err(),
        ActionFailure::Unavailable(action.kind())
    );
}

#[tokio::test]
async fn a_failing_area_source_reports_the_failure() {
    let ports = decision_ports();
    ports.areas.fail_next_with(StorageError::Unavailable);
    let executor = executors(&ports).save_watchlist;

    let outcome =
        ActionExecutor::<FakeUnit>::describe(&executor, Uuid::nil(), &save_watchlist(3)).await;

    assert_eq!(
        outcome.unwrap_err(),
        ActionFailure::Storage(StorageError::Unavailable)
    );
}
