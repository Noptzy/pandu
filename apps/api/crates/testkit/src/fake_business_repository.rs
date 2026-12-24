use pandu_domain::StorageError;
use pandu_domain::business::Business;
use pandu_domain::business::{BusinessRepository, BusinessWriteError};
use uuid::Uuid;

use crate::fake_user_store::FakeUserStore;

impl FakeUserStore {
    fn by_owner(&self, owner_id: Uuid) -> Result<Option<Business>, StorageError> {
        Ok(self.by_id(owner_id)?.map(|account| account.business))
    }

    fn replace(&self, business: &Business) -> Result<(), BusinessWriteError> {
        if let Some(error) = self
            .state
            .update_failure
            .lock()
            .expect("failure lock")
            .take()
        {
            return Err(error);
        }
        let known = self.state.known_areas.lock().expect("areas lock").clone();
        let unknown_area = business
            .profile()
            .current_area
            .is_some_and(|area| known.is_some_and(|areas| !areas.contains(&area)));
        if unknown_area {
            return Err(BusinessWriteError::UnknownArea);
        }
        let mut accounts = self.state.accounts.lock().expect("accounts lock");
        let stored = accounts
            .iter_mut()
            .find(|account| account.business.id() == business.id())
            .ok_or(BusinessWriteError::Missing)?;
        stored.business = business.clone();
        Ok(())
    }

    fn erase(&self, business: &Business) -> Result<(), BusinessWriteError> {
        if let Some(error) = self
            .state
            .delete_failure
            .lock()
            .expect("failure lock")
            .take()
        {
            return Err(error);
        }
        let mut accounts = self.state.accounts.lock().expect("accounts lock");
        let before = accounts.len();
        accounts.retain(|account| account.business.id() != business.id());
        if accounts.len() == before {
            return Err(BusinessWriteError::Missing);
        }
        Ok(())
    }
}

impl BusinessRepository for FakeUserStore {
    fn find_by_owner(
        &self,
        owner_id: Uuid,
    ) -> impl Future<Output = Result<Option<Business>, StorageError>> + Send {
        std::future::ready(self.by_owner(owner_id))
    }

    fn update(
        &self,
        business: &Business,
    ) -> impl Future<Output = Result<(), BusinessWriteError>> + Send {
        std::future::ready(self.replace(business))
    }

    fn delete_with_account(
        &self,
        business: &Business,
    ) -> impl Future<Output = Result<(), BusinessWriteError>> + Send {
        std::future::ready(self.erase(business))
    }
}
