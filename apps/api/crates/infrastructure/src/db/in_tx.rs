use std::sync::Arc;
use std::time::Duration;

use rand::RngExt;
use sea_orm::{DatabaseConnection, DatabaseTransaction, DbErr, RuntimeErr, TransactionTrait};
use tokio::time::sleep;

pub const MAX_RETRIES: u32 = 3;
const STILL_IN_USE: &str = "transaction is still in use after its work ended";
const FIRST_DELAY_MILLIS: u64 = 10;
const RETRYABLE_SQLSTATES: [&str; 2] = ["40001", "40P01"];

pub trait Transient {
    fn is_transient(&self) -> bool;
}

impl Transient for DbErr {
    fn is_transient(&self) -> bool {
        let (Self::Conn(RuntimeErr::SqlxError(cause))
        | Self::Exec(RuntimeErr::SqlxError(cause))
        | Self::Query(RuntimeErr::SqlxError(cause))) = self
        else {
            return false;
        };
        let Some(error) = cause.as_database_error() else {
            return false;
        };
        error
            .code()
            .is_some_and(|code| RETRYABLE_SQLSTATES.contains(&code.as_ref()))
    }
}

pub async fn in_tx<T, E, W, F>(db: &DatabaseConnection, work: W) -> Result<T, E>
where
    E: From<DbErr> + Transient,
    W: Fn(Arc<DatabaseTransaction>) -> F,
    F: Future<Output = Result<T, E>>,
{
    let mut retries = 0;
    loop {
        match attempt(db, &work).await {
            Err(error) if error.is_transient() && retries < MAX_RETRIES => {
                retries += 1;
                tracing::warn!(retries, "transaction conflicted and is retried");
                sleep(jittered_delay(retries)).await;
            }
            outcome => return outcome,
        }
    }
}

async fn attempt<T, E, W, F>(db: &DatabaseConnection, work: &W) -> Result<T, E>
where
    E: From<DbErr>,
    W: Fn(Arc<DatabaseTransaction>) -> F,
    F: Future<Output = Result<T, E>>,
{
    let transaction = Arc::new(db.begin().await?);
    let outcome = work(Arc::clone(&transaction)).await;
    let transaction =
        Arc::into_inner(transaction).ok_or_else(|| DbErr::Custom(STILL_IN_USE.to_owned()))?;
    match outcome {
        Ok(value) => {
            transaction.commit().await?;
            Ok(value)
        }
        Err(error) => {
            if let Err(cause) = transaction.rollback().await {
                tracing::warn!(error = %cause, "transaction rollback failed");
            }
            Err(error)
        }
    }
}

fn jittered_delay(retries: u32) -> Duration {
    let ceiling = FIRST_DELAY_MILLIS << retries;
    Duration::from_millis(rand::rng().random_range(ceiling / 2..=ceiling))
}
