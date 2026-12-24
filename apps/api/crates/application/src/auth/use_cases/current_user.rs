use pandu_domain::user::UserRepository;

use crate::auth::error::AuthError;
use crate::auth::owner::AuthenticatedOwner;
use crate::auth::views::CurrentUser;

pub struct CurrentUserUseCase<U> {
    users: U,
}

impl<U: UserRepository> CurrentUserUseCase<U> {
    pub const fn new(users: U) -> Self {
        Self { users }
    }

    pub async fn execute(&self, owner: &AuthenticatedOwner) -> Result<CurrentUser, AuthError> {
        let account = self
            .users
            .find_by_id(owner.user_id)
            .await?
            .ok_or(AuthError::Unauthenticated)?;
        if account.business.id() != owner.business_id {
            return Err(AuthError::Forbidden);
        }
        Ok(CurrentUser::new(&account))
    }
}
