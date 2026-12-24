use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::email::Email;
use super::password_hash::PasswordHash;
use super::person_name::PersonName;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct User {
    id: Uuid,
    name: PersonName,
    email: Email,
    password_hash: PasswordHash,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl User {
    #[must_use]
    pub fn register(
        id: Uuid,
        name: PersonName,
        email: Email,
        password_hash: PasswordHash,
        registered_at: DateTime<Utc>,
    ) -> Self {
        Self::restore(id, name, email, password_hash, registered_at, registered_at)
    }

    #[must_use]
    pub fn restore(
        id: Uuid,
        name: PersonName,
        email: Email,
        password_hash: PasswordHash,
        created_at: DateTime<Utc>,
        updated_at: DateTime<Utc>,
    ) -> Self {
        Self {
            id,
            name,
            email,
            password_hash,
            created_at,
            updated_at,
        }
    }

    #[must_use]
    pub const fn id(&self) -> Uuid {
        self.id
    }

    #[must_use]
    pub const fn name(&self) -> &PersonName {
        &self.name
    }

    #[must_use]
    pub const fn email(&self) -> &Email {
        &self.email
    }

    #[must_use]
    pub const fn password_hash(&self) -> &PasswordHash {
        &self.password_hash
    }

    #[must_use]
    pub const fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }

    #[must_use]
    pub const fn updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }

    pub fn change_password_hash(&mut self, password_hash: PasswordHash, changed_at: DateTime<Utc>) {
        self.password_hash = password_hash;
        self.updated_at = changed_at;
    }
}
