use pandu_testkit::kitchen_seed::{
    SEEDED_IMPORT_TOKEN, SEEDED_MENU_ITEM_ID, SEEDED_SALE_ID, seeded_kitchen,
};
use pandu_testkit::{FakeClock, sample_account};

#[test]
fn the_seed_belongs_to_the_owner_and_holds_one_pending_preview() {
    let owner = sample_account("rani@kopi.id", "Kopi Senja");

    let ports = seeded_kitchen(&owner, FakeClock::default());

    let business = owner.business.id();
    assert_eq!(ports.store.menu_items()[0].id, SEEDED_MENU_ITEM_ID);
    assert_eq!(ports.store.menu_items()[0].business_id, business);
    assert_eq!(ports.store.stored_sales()[0].id, SEEDED_SALE_ID);
    let preview = ports.previews.preview_of(business).unwrap();
    assert_eq!(preview.token, SEEDED_IMPORT_TOKEN);
}
