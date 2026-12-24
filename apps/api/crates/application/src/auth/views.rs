use uuid::Uuid;

use pandu_domain::session::SessionToken;
use pandu_domain::user::Account;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BusinessSummary {
    pub id: Uuid,
    pub name: String,
    pub onboarded: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CurrentUser {
    pub id: Uuid,
    pub name: String,
    pub first_name: String,
    pub email: String,
    pub business: BusinessSummary,
}

impl CurrentUser {
    #[must_use]
    pub fn new(account: &Account) -> Self {
        Self {
            id: account.user.id(),
            name: account.user.name().as_str().to_owned(),
            first_name: account.user.name().first_name().to_owned(),
            email: account.user.email().as_str().to_owned(),
            business: BusinessSummary {
                id: account.business.id(),
                name: account.business.name().as_str().to_owned(),
                onboarded: account.business.has_completed_welcome(),
            },
        }
    }

    #[must_use]
    pub const fn onboarded(&self) -> bool {
        self.business.onboarded
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignedIn {
    pub token: SessionToken,
    pub current: CurrentUser,
}
