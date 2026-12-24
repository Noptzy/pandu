use pandu_application::watchlist::WatchlistView;
use pandu_domain::area::Profile;
use pandu_domain::watchlist::{SavedBy, WatchlistEntry, WatchlistItem};
use pandu_testkit::decision_world::decision_ports;
use uuid::Uuid;

#[tokio::test]
async fn a_view_joins_the_item_with_the_scored_area() {
    let ports = decision_ports();
    let board =
        pandu_application::watchlist::area_lookup::AreaLookup::new(ports.areas, ports.cache)
            .board(Profile::Coffee)
            .await
            .unwrap();
    let area = &board[0];
    let entry = WatchlistEntry {
        item: WatchlistItem {
            id: Uuid::from_u128(1),
            business_id: Uuid::from_u128(2),
            area_id: area.id,
            profile: Profile::Coffee,
            note: None,
            saved_by: SavedBy::Assistant,
            saved_by_user: Uuid::from_u128(3),
            created_at: pandu_domain::ports::Clock::now(&ports.clock),
        },
        saved_by_name: "Rani".to_owned(),
    };

    let view = WatchlistView::compose(&entry, area);

    assert_eq!(view.area_name, area.name);
    assert_eq!(view.score, area.score);
    assert_eq!(view.rank, area.rank);
    assert_eq!(view.note, None);
    assert_eq!(view.saved_by_name, "Rani");
}
