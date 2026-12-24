#[path = "common/archive.rs"]
mod archive;
#[path = "common/workbook.rs"]
mod workbook;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use pandu_domain::ports::{MAX_FILE_BYTES, SheetError, SheetReader, SheetRow};
use pandu_infrastructure::files::SpreadsheetReader;
use pandu_infrastructure::files::sheet_reader::MAX_ENCODED_CHARS;
use workbook::{text, workbook};

async fn read(name: &str, encoded: &str) -> Result<Vec<SheetRow>, SheetError> {
    SpreadsheetReader::new().read(name, encoded).await
}

#[tokio::test]
async fn csv_and_workbooks_are_read_and_the_content_decides_the_format() {
    let csv = STANDARD.encode("tanggal,produk\n2026-12-17,Kopi\n");
    let sheet = format!(r#"<row r="1">{}</row>"#, text("A1", "tanggal"));
    let xlsx = STANDARD.encode(workbook(&sheet));

    assert_eq!(read("Jual.CSV", &csv).await.unwrap().len(), 2);
    assert_eq!(read("jual.txt", &csv).await.unwrap().len(), 2);
    assert_eq!(read("jual.xlsx", &xlsx).await.unwrap().len(), 1);
    assert_eq!(read("salah-nama.csv", &xlsx).await.unwrap().len(), 1);
}

#[tokio::test]
async fn wrong_types_are_told_apart() {
    let csv = STANDARD.encode("a,b");

    assert_eq!(read("jual.xlsx", &csv).await, Err(SheetError::Unreadable));
    assert_eq!(read("jual.pdf", &csv).await, Err(SheetError::Unsupported));
    assert_eq!(read("jual.csv", "%%%").await, Err(SheetError::NotBase64));
    assert_eq!(read("jual.csv", "").await, Ok(Vec::new()));
}

#[tokio::test]
async fn files_over_two_megabytes_are_refused_before_parsing() {
    let one_byte_over = STANDARD.encode(vec![b'a'; MAX_FILE_BYTES + 1]);
    let far_over = "A".repeat(MAX_ENCODED_CHARS + 4);

    assert!(one_byte_over.len() <= MAX_ENCODED_CHARS);
    assert_eq!(
        read("jual.csv", &one_byte_over).await,
        Err(SheetError::TooLarge)
    );
    assert_eq!(read("jual.csv", &far_over).await, Err(SheetError::TooLarge));
}

#[tokio::test]
async fn parsing_waits_for_a_free_slot_and_then_gives_up() {
    let reader = SpreadsheetReader::with_slots(0);

    let found = reader.read("jual.csv", "YQ==").await;

    assert_eq!(found, Err(SheetError::Busy));
}
