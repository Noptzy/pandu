use chrono::TimeDelta;
use pandu_application::sales::import::ImportPreview;
use pandu_application::sales::{ImportError, PreviewImportUseCase, SalesError};
use pandu_domain::StorageError;
use pandu_domain::ports::{Clock, PREVIEW_TTL, SheetError};
use pandu_testkit::kitchen_world::{KitchenPorts, kitchen_owner, sample_menu, sample_sale};
use pandu_testkit::text_table;

const HEADER: [&str; 4] = ["tanggal", "produk", "jumlah", "pendapatan"];

fn seeded(lines: &[&[&str]]) -> KitchenPorts {
    let ports = KitchenPorts::default();
    let item = sample_menu(kitchen_owner(1).business_id, 1, "Cappuccino");
    ports.store.seed_menu(item.clone());
    ports
        .store
        .seed_sale(sample_sale(&item, 10, "2026-12-16", 2));
    ports.reader.answer_with(text_table(lines));
    ports
}

async fn previewed(ports: &KitchenPorts) -> Result<ImportPreview, SalesError> {
    PreviewImportUseCase::new(
        ports.store.clone(),
        ports.store.clone(),
        ports.reader.clone(),
        ports.previews.clone(),
        ports.clock.clone(),
    )
    .execute(&kitchen_owner(1), "penjualan.csv", "ignored")
    .await
}

#[tokio::test]
async fn only_valid_rows_are_kept_for_fifteen_minutes_and_nothing_is_saved() {
    let ports = seeded(&[
        &HEADER,
        &["2026-12-17", "Cappuccino", "1", "24000"],
        &["2026-12-16", "Cappuccino", "2", "48000"],
        &["2026-12-17", "Teh", "1", "1"],
    ]);

    let preview = previewed(&ports).await.unwrap();

    assert_eq!(preview.summary.total, 3);
    assert_eq!(
        (
            preview.summary.valid,
            preview.summary.duplicate,
            preview.summary.invalid
        ),
        (1, 1, 1)
    );
    let stored = ports
        .previews
        .preview_of(kitchen_owner(1).business_id)
        .unwrap();
    assert_eq!(stored.token, preview.token);
    assert_eq!(stored.pending.rows.len(), 1);
    assert_eq!(stored.time_to_live, PREVIEW_TTL);
    assert_eq!(
        preview.expires_at,
        ports.clock.now() + TimeDelta::minutes(15)
    );
    assert_eq!(ports.store.stored_sales().len(), 1);
}

#[tokio::test]
async fn files_without_rows_or_columns_are_refused_before_anything_is_stored() {
    for (lines, expected) in [
        (vec![], ImportError::Empty),
        (vec![&HEADER[..]], ImportError::Empty),
        (
            vec![&["tanggal", "produk"][..]],
            ImportError::MissingColumns(vec!["jumlah", "pendapatan"]),
        ),
    ] {
        let ports = seeded(&lines);

        let result = previewed(&ports).await;

        assert_eq!(result, Err(SalesError::Import(expected)));
        assert!(
            ports
                .previews
                .preview_of(kitchen_owner(1).business_id)
                .is_none()
        );
    }
}

#[tokio::test]
async fn more_than_five_thousand_rows_are_refused() {
    let row: &[&str] = &["2026-12-17", "Cappuccino", "1", "1"];
    let mut lines: Vec<&[&str]> = vec![&HEADER];
    lines.extend(std::iter::repeat_n(row, 5_001));
    let ports = seeded(&lines);

    assert_eq!(
        previewed(&ports).await,
        Err(SalesError::Import(ImportError::Sheet(
            SheetError::TooManyRows
        )))
    );
}

#[tokio::test]
async fn reader_and_store_failures_surface() {
    let ports = seeded(&[&HEADER]);
    ports.reader.fail_with(SheetError::TooLarge);
    assert_eq!(
        previewed(&ports).await,
        Err(SalesError::Import(ImportError::Sheet(SheetError::TooLarge)))
    );

    let ports = seeded(&[&HEADER, &["2026-12-17", "Cappuccino", "1", "1"]]);
    ports.previews.fail_with(StorageError::Unavailable);
    assert_eq!(
        previewed(&ports).await,
        Err(SalesError::Infrastructure(StorageError::Unavailable))
    );
}
