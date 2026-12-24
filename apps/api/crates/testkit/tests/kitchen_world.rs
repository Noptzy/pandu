use pandu_testkit::kitchen_world::{day, kitchen_owner, moment, sample_menu, sample_sale};

#[test]
fn owners_and_samples_are_deterministic_and_priced_from_the_menu() {
    let owner = kitchen_owner(1);
    let item = sample_menu(owner.business_id, 2, "Latte");
    let sale = sample_sale(&item, 3, "2026-12-16", 4);

    assert_ne!(owner.business_id, kitchen_owner(2).business_id);
    assert_eq!(sale.facts.date, day("2026-12-16"));
    assert_eq!(sale.facts.revenue, 4 * item.fields.price);
    assert_eq!((moment(1) - moment(0)).num_seconds(), 1);
}
