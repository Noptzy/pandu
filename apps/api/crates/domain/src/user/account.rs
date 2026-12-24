use crate::business::Business;
use crate::user::User;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    pub user: User,
    pub business: Business,
}
