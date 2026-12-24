use std::collections::HashSet;

use chrono::{DateTime, Utc};
use pandu_domain::ports::{Clock, ImportStore, PendingImport};
use pandu_domain::sales::{Sale, SaleFacts, SaleRange, SaleRepository, SaleWriteError};
use uuid::Uuid;

use crate::auth::owner::AuthenticatedOwner;
use crate::sales::error::{ImportError, SalesError};

const MAX_TOKEN_LENGTH: usize = 128;

pub struct CommitImportUseCase<S, P, C> {
    sales: S,
    previews: P,
    clock: C,
}

impl<S: SaleRepository, P: ImportStore, C: Clock> CommitImportUseCase<S, P, C> {
    pub const fn new(sales: S, previews: P, clock: C) -> Self {
        Self {
            sales,
            previews,
            clock,
        }
    }

    pub async fn execute(
        &self,
        owner: &AuthenticatedOwner,
        token: &str,
    ) -> Result<usize, SalesError> {
        if token.is_empty() || token.len() > MAX_TOKEN_LENGTH {
            return Err(ImportError::UnknownToken.into());
        }
        let now = self.clock.now();
        let pending = self
            .previews
            .take(owner.business_id, token)
            .await?
            .filter(|pending| pending.expires_at > now)
            .ok_or(ImportError::UnknownToken)?;
        let stored = self.store(owner.business_id, &pending, now).await;
        if matches!(stored, Err(SalesError::Infrastructure(_))) {
            self.give_back(owner.business_id, token, &pending, now)
                .await;
        }
        stored
    }

    async fn store(
        &self,
        business_id: Uuid,
        pending: &PendingImport,
        now: DateTime<Utc>,
    ) -> Result<usize, SalesError> {
        let fresh = self.still_new(business_id, &pending.rows).await?;
        if fresh.is_empty() {
            return Ok(0);
        }
        let sales: Vec<Sale> = fresh
            .into_iter()
            .map(|facts| Sale {
                id: Uuid::now_v7(),
                business_id,
                facts,
                created_at: now,
            })
            .collect();
        self.sales
            .insert(&sales)
            .await
            .map_err(|error| match error {
                SaleWriteError::UnknownMenuItem => SalesError::MenuChanged,
                SaleWriteError::Storage(storage) => SalesError::Infrastructure(storage),
            })?;
        Ok(sales.len())
    }

    async fn still_new(
        &self,
        business_id: Uuid,
        rows: &[SaleFacts],
    ) -> Result<Vec<SaleFacts>, SalesError> {
        let dates = rows.iter().map(|row| row.date);
        let Some((from, to)) = dates.clone().min().zip(dates.max()) else {
            return Ok(Vec::new());
        };
        let stored: HashSet<SaleFacts> = self
            .sales
            .facts_between(business_id, SaleRange { from, to })
            .await?
            .into_iter()
            .collect();
        Ok(rows
            .iter()
            .filter(|row| !stored.contains(row))
            .copied()
            .collect())
    }

    async fn give_back(
        &self,
        business_id: Uuid,
        token: &str,
        pending: &PendingImport,
        now: DateTime<Utc>,
    ) {
        let Ok(left) = (pending.expires_at - now).to_std() else {
            return;
        };
        if let Err(error) = self
            .previews
            .restore(business_id, token, pending, left)
            .await
        {
            tracing::warn!(%error, "pratinjau impor tidak bisa dikembalikan");
        }
    }
}
