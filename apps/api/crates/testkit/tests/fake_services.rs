use pandu_application::menu::MenuListInput;
use pandu_testkit::FakeServices;
use pandu_testkit::decision_world::{add_command, owner};
use pandu_testkit::kitchen_world::{kitchen_owner, sample_menu};

#[tokio::test]
async fn what_the_use_cases_save_is_visible_in_the_stores() {
    let services = FakeServices::default();

    services
        .use_cases()
        .watchlist
        .add(&owner(1), add_command(5, "makan"))
        .await
        .unwrap();

    assert_eq!(services.decisions.watchlist.items().len(), 1);
}

#[tokio::test]
async fn what_is_seeded_in_the_stores_is_served_by_the_use_cases() {
    let services = FakeServices::default();
    let owner = kitchen_owner(1);
    services
        .decisions
        .kitchen
        .store
        .seed_menu(sample_menu(owner.business_id, 1, "Latte"));

    let page = services
        .use_cases()
        .menu
        .list(&owner, MenuListInput::default())
        .await
        .unwrap();

    assert_eq!(page.items.len(), 1);
}

#[test]
fn the_state_follows_the_chosen_settings() {
    let services = FakeServices {
        expose_docs: true,
        cookie_secure: true,
        ..FakeServices::default()
    };

    let state = services.state();

    assert!(state.expose_docs);
    assert!(state.cookie_secure);
}
