use pandu_domain::ports::{SheetCell, SheetError, SheetReader};
use pandu_testkit::{FakeSheetReader, text_table};

#[tokio::test]
async fn it_answers_with_what_it_was_told() {
    let reader = FakeSheetReader::default();
    assert_eq!(reader.read("a.csv", "").await, Ok(Vec::new()));

    reader.answer_with(text_table(&[&["a", ""]]));
    let rows = reader.read("a.csv", "").await.unwrap();
    reader.fail_with(SheetError::Busy);

    assert_eq!(rows[0].line, 1);
    assert_eq!(
        rows[0].cells,
        [SheetCell::Text("a".to_owned()), SheetCell::Empty]
    );
    assert_eq!(reader.read("a.csv", "").await, Err(SheetError::Busy));
}
