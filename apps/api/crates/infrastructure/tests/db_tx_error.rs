use pandu_infrastructure::db::in_tx::Transient;
use pandu_infrastructure::db::tx_error::TxError;
use sea_orm::DbErr;

#[test]
fn a_refusal_keeps_its_reason_and_never_becomes_a_storage_error() {
    let refused: TxError<&str> = TxError::Refused("sudah ada");

    assert!(!refused.is_transient());
    assert_eq!(refused.resolve(|_| "penyimpanan"), "sudah ada");
}

#[test]
fn a_database_error_is_translated_by_the_caller() {
    let failed: TxError<String> = DbErr::Custom("putus".to_owned()).into();

    assert!(!failed.is_transient());
    assert!(failed.resolve(ToString::to_string).contains("putus"));
}
