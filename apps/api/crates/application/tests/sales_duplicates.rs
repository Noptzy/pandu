use pandu_application::sales::{ListDuplicateSalesUseCase, MAX_DUPLICATE_ROWS};
use pandu_testkit::kitchen_world::{KitchenPorts, kitchen_owner, sample_menu, sample_sale};

#[tokio::test]
async fn only_the_extra_copies_count_and_only_within_one_business() {
    let ports = KitchenPorts::default();
    let mine = sample_menu(kitchen_owner(1).business_id, 1, "Cappuccino");
    let theirs = sample_menu(kitchen_owner(2).business_id, 2, "Cappuccino");
    ports.store.seed_menu(mine.clone());
    ports.store.seed_menu(theirs.clone());
    for id in [10, 11, 12] {
        ports
            .store
            .seed_sale(sample_sale(&mine, id, "2026-12-17", 2));
    }
    ports
        .store
        .seed_sale(sample_sale(&mine, 13, "2026-12-17", 3));
    ports
        .store
        .seed_sale(sample_sale(&theirs, 14, "2026-12-17", 2));

    let found = ListDuplicateSalesUseCase::new(ports.store.clone())
        .execute(&kitchen_owner(1))
        .await
        .unwrap();

    assert_eq!(found.count, 2);
    let ids: Vec<u128> = found.rows.iter().map(|row| row.sale.id.as_u128()).collect();
    assert_eq!(ids, [11, 12]);
}

#[tokio::test]
async fn the_count_stays_exact_when_the_list_is_cut() {
    let ports = KitchenPorts::default();
    let item = sample_menu(kitchen_owner(1).business_id, 1, "Cappuccino");
    ports.store.seed_menu(item.clone());
    for id in 0..=(MAX_DUPLICATE_ROWS as u128 + 1) {
        ports
            .store
            .seed_sale(sample_sale(&item, id + 10, "2026-12-17", 2));
    }

    let found = ListDuplicateSalesUseCase::new(ports.store.clone())
        .execute(&kitchen_owner(1))
        .await
        .unwrap();

    assert_eq!(found.count, MAX_DUPLICATE_ROWS as u64 + 1);
    assert_eq!(found.rows.len(), MAX_DUPLICATE_ROWS);
}
