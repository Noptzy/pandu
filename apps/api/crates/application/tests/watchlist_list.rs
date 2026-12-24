use chrono::TimeDelta;
use pandu_application::watchlist::WatchlistError;
use pandu_domain::StorageError;
use pandu_domain::area::Profile;
use pandu_testkit::decision_world::{
    add_command, add_watchlist, decision_ports, list_watchlist, owner,
};

#[tokio::test]
async fn items_are_listed_newest_first_with_the_score_of_their_profile() {
    let ports = decision_ports();
    let add = add_watchlist(&ports);
    add.execute(&owner(1), add_command(1, "kopi"))
        .await
        .unwrap();
    ports.clock.advance(TimeDelta::minutes(1));
    add.execute(&owner(1), add_command(2, "makan"))
        .await
        .unwrap();
    add.execute(&owner(2), add_command(3, "kopi"))
        .await
        .unwrap();

    let listed = list_watchlist(&ports).execute(&owner(1)).await.unwrap();

    let spots: Vec<_> = listed.iter().map(|v| (v.area_id, v.profile)).collect();
    assert_eq!(spots, [(2, Profile::Eatery), (1, Profile::Coffee)]);
}

#[tokio::test]
async fn an_empty_list_reads_no_scores() {
    let ports = decision_ports();

    let listed = list_watchlist(&ports).execute(&owner(1)).await.unwrap();

    assert_eq!(listed.len(), 0);
    assert_eq!(ports.areas.list_calls(), 0);
}

#[tokio::test]
async fn an_item_on_a_missing_area_is_corrupt_data() {
    let ports = decision_ports();
    add_watchlist(&ports)
        .execute(&owner(1), add_command(1, "kopi"))
        .await
        .unwrap();
    let emptied = pandu_testkit::decision_world::DecisionPorts {
        areas: pandu_testkit::FakeAreaRepository::default(),
        cache: pandu_testkit::FakeScoreCache::default(),
        ..ports
    };

    let outcome = list_watchlist(&emptied).execute(&owner(1)).await;

    assert!(matches!(
        outcome,
        Err(WatchlistError::Infrastructure(StorageError::Corrupt(_)))
    ));
}

#[tokio::test]
async fn a_failing_store_reports_the_failure() {
    let ports = decision_ports();
    ports.watchlist.fail_next_with(StorageError::Unavailable);

    let outcome = list_watchlist(&ports).execute(&owner(1)).await;

    assert_eq!(
        outcome.unwrap_err(),
        WatchlistError::Infrastructure(StorageError::Unavailable)
    );
}
