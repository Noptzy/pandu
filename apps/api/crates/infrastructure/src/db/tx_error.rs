use sea_orm::DbErr;

use super::in_tx::Transient;

#[derive(Debug)]
pub enum TxError<E> {
    Database(DbErr),
    Refused(E),
}

impl<E> TxError<E> {
    pub fn resolve(self, storage: impl FnOnce(&DbErr) -> E) -> E {
        match self {
            Self::Database(error) => storage(&error),
            Self::Refused(reason) => reason,
        }
    }
}

impl<E> From<DbErr> for TxError<E> {
    fn from(error: DbErr) -> Self {
        Self::Database(error)
    }
}

impl<E> Transient for TxError<E> {
    fn is_transient(&self) -> bool {
        matches!(self, Self::Database(error) if error.is_transient())
    }
}
