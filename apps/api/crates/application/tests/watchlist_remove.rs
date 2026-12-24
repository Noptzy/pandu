use pandu_application::watchlist::WatchlistError;
use pandu_domain::StorageError;
use pandu_testkit::decision_world::{
    add_command, add_watchlist, decision_ports, owner, remove_watchlist,
};
use uuid::Uuid;

#[tokio::test]
async fn the_owner_can_remove_an_item_once() {
    let ports = decision_ports();
    let view = add_watchlist(&ports)
        .execute(&owner(1), add_command(1, "kopi"))
        .await
        .unwrap();
    let remove = remove_watchlist(&ports);

    remove.execute(&owner(1), view.id).await.unwrap();

    assert_eq!(ports.watchlist.items().len(), 0);
    assert_eq!(
        remove.execute(&owner(1), view.id).await,
        Err(WatchlistError::NotFound)
    );
}

#[tokio::test]
async fn another_business_cannot_remove_it() {
    let ports = decision_ports();
    let view = add_watchlist(&ports)
        .execute(&owner(1), add_command(1, "kopi"))
        .await
        .unwrap();

    let outcome = remove_watchlist(&ports).execute(&owner(2), view.id).await;

    assert_eq!(outcome, Err(WatchlistError::NotFound));
    assert_eq!(ports.watchlist.items().len(), 1);
}

#[tokio::test]
async fn a_failing_store_removes_nothing() {
    let ports = decision_ports();
    ports.watchlist.fail_next_with(StorageError::Unavailable);

    let outcome = remove_watchlist(&ports)
        .execute(&owner(1), Uuid::nil())
        .await;

    assert_eq!(
        outcome,
        Err(WatchlistError::Infrastructure(StorageError::Unavailable))
    );
}
