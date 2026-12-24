use pandu_domain::StorageError;
use pandu_infrastructure::db::map_db_err::map_db_err;
use sea_orm::{ConnAcquireErr, DbErr, RuntimeErr};

fn is_corrupt(error: &StorageError) -> bool {
    matches!(error, StorageError::Corrupt(_))
}

#[test]
fn a_lost_or_unobtainable_connection_is_unavailable() {
    for error in [
        DbErr::ConnectionAcquire(ConnAcquireErr::Timeout),
        DbErr::ConnectionAcquire(ConnAcquireErr::ConnectionClosed),
        DbErr::Conn(RuntimeErr::Internal("putus".to_owned())),
    ] {
        assert_eq!(map_db_err(&error), StorageError::Unavailable);
    }
}

#[test]
fn a_failed_statement_is_unavailable() {
    for error in [
        DbErr::Query(RuntimeErr::Internal("gagal".to_owned())),
        DbErr::Exec(RuntimeErr::Internal("gagal".to_owned())),
        DbErr::Custom("lain".to_owned()),
        DbErr::RecordNotFound("tidak ada".to_owned()),
    ] {
        assert_eq!(map_db_err(&error), StorageError::Unavailable);
    }
}

#[test]
fn a_row_that_does_not_fit_the_schema_is_corrupt() {
    for error in [
        DbErr::Type("kolom".to_owned()),
        DbErr::Json("rusak".to_owned()),
        DbErr::TryIntoErr {
            from: "i64",
            into: "i16",
            source: "terlalu besar".into(),
        },
    ] {
        assert!(is_corrupt(&map_db_err(&error)));
    }
}

#[test]
fn the_driver_message_never_leaks_into_the_error() {
    let leaked = "password=rahasia host=10.0.0.5";
    let mapped = map_db_err(&DbErr::Type(leaked.to_owned()));
    assert!(!mapped.to_string().contains("rahasia"));
    assert!(!mapped.to_string().contains("10.0.0.5"));
}
