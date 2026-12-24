use pandu_domain::business::{BusinessRepository, BusinessWriteError};
use pandu_domain::session::SessionStore;

use crate::auth::owner::AuthenticatedOwner;
use crate::auth::security_log;
use crate::business::commands::DeleteBusinessCommand;
use crate::business::error::BusinessError;

pub struct DeleteBusinessUseCase<B, S> {
    businesses: B,
    sessions: S,
}

impl<B: BusinessRepository, S: SessionStore> DeleteBusinessUseCase<B, S> {
    pub const fn new(businesses: B, sessions: S) -> Self {
        Self {
            businesses,
            sessions,
        }
    }

    pub async fn execute(
        &self,
        owner: &AuthenticatedOwner,
        command: DeleteBusinessCommand,
    ) -> Result<(), BusinessError> {
        let business = self
            .businesses
            .find_by_owner(owner.user_id)
            .await?
            .ok_or(BusinessError::NotFound)?;
        if business.id() != owner.business_id {
            return Err(BusinessError::Forbidden);
        }
        if command.confirm_name.trim() != business.name().as_str() {
            return Err(BusinessError::ConfirmMismatch);
        }
        self.businesses
            .delete_with_account(&business)
            .await
            .map_err(|error| match error {
                BusinessWriteError::UnknownArea | BusinessWriteError::Missing => {
                    BusinessError::NotFound
                }
                BusinessWriteError::Storage(storage) => BusinessError::Infrastructure(storage),
            })?;
        security_log::account_deleted(owner.user_id, business.id());
        if let Err(error) = self.sessions.revoke_all(owner.user_id).await {
            tracing::warn!(%error, "sesi pemilik yang dihapus belum bisa dicabut");
        }
        Ok(())
    }
}
