use pandu_application::watchlist::{WatchlistCatalog, WatchlistError, WatchlistUseCases};
use pandu_testkit::decision_world::{add_command, decision_ports, owner};

#[tokio::test]
async fn adds_lists_and_removes_through_the_trait() {
    let ports = decision_ports();
    let built = WatchlistUseCases::new(
        ports.watchlist.clone(),
        ports.areas.clone(),
        ports.cache.clone(),
        ports.clock.clone(),
    );
    let catalog: &dyn WatchlistCatalog = &built;
    let owner = owner(1);

    let added = catalog.add(&owner, add_command(3, "kopi")).await.unwrap();
    let listed = catalog.list(&owner).await.unwrap();
    catalog.remove(&owner, added.id).await.unwrap();
    let gone = catalog.remove(&owner, added.id).await;

    assert_eq!(listed, [added]);
    assert_eq!(gone, Err(WatchlistError::NotFound));
    assert_eq!(catalog.list(&owner).await.unwrap().len(), 0);
}
