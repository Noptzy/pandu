use chrono::TimeDelta;
use pandu_application::sales::{CommitImportUseCase, PreviewImportUseCase};
use pandu_domain::ports::PREVIEW_TTL;
use pandu_testkit::kitchen_world::{KitchenPorts, kitchen_owner, sample_menu};
use pandu_testkit::text_table;

#[tokio::test]
async fn a_preview_can_still_be_saved_one_second_before_it_expires() {
    let ports = KitchenPorts::default();
    let owner = kitchen_owner(1);
    ports
        .store
        .seed_menu(sample_menu(owner.business_id, 1, "Cappuccino"));
    ports.reader.answer_with(text_table(&[
        &["tanggal", "produk", "jumlah", "pendapatan"],
        &["2026-12-17", "Cappuccino", "1", "24000"],
    ]));
    let preview = PreviewImportUseCase::new(
        ports.store.clone(),
        ports.store.clone(),
        ports.reader.clone(),
        ports.previews.clone(),
        ports.clock.clone(),
    )
    .execute(&owner, "a.csv", "x")
    .await
    .unwrap();
    let almost = TimeDelta::from_std(PREVIEW_TTL).unwrap() - TimeDelta::seconds(1);
    ports.clock.advance(almost);

    let saved = CommitImportUseCase::new(
        ports.store.clone(),
        ports.previews.clone(),
        ports.clock.clone(),
    )
    .execute(&owner, &preview.token)
    .await;

    assert_eq!(saved, Ok(1));
}
