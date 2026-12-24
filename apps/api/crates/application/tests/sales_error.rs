use pandu_application::sales::{ImportError, RangeIssue, SalesError};
use pandu_domain::ports::SheetError;
use pandu_domain::sales::SaleFieldError;

#[test]
fn messages_carry_the_counts_and_the_missing_columns() {
    let fields = SalesError::InvalidInput(vec![SaleFieldError::DateInvalid]);
    let columns = SalesError::from(ImportError::MissingColumns(vec!["jumlah", "produk"]));

    assert_eq!(fields.to_string(), "1 isian tidak valid");
    assert_eq!(columns.to_string(), "kolom tidak lengkap: jumlah, produk");
}

#[test]
fn inner_errors_are_shown_as_they_are() {
    assert_eq!(
        SalesError::from(ImportError::from(SheetError::Busy)).to_string(),
        "pembaca file sedang penuh"
    );
    assert_eq!(
        SalesError::from(RangeIssue::Order).to_string(),
        "tanggal awal melewati tanggal akhir"
    );
}
