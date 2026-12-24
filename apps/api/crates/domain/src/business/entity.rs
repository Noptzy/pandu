use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::name::BusinessName;
use super::welcome::WelcomeProfile;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Business {
    id: Uuid,
    owner_id: Uuid,
    name: BusinessName,
    profile: WelcomeProfile,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl Business {
    #[must_use]
    pub fn create(id: Uuid, owner_id: Uuid, name: BusinessName, created_at: DateTime<Utc>) -> Self {
        Self::restore(
            id,
            owner_id,
            name,
            WelcomeProfile::default(),
            created_at,
            created_at,
        )
    }

    #[must_use]
    pub fn restore(
        id: Uuid,
        owner_id: Uuid,
        name: BusinessName,
        profile: WelcomeProfile,
        created_at: DateTime<Utc>,
        updated_at: DateTime<Utc>,
    ) -> Self {
        Self {
            id,
            owner_id,
            name,
            profile,
            created_at,
            updated_at,
        }
    }

    #[must_use]
    pub const fn id(&self) -> Uuid {
        self.id
    }

    #[must_use]
    pub const fn owner_id(&self) -> Uuid {
        self.owner_id
    }

    #[must_use]
    pub const fn name(&self) -> &BusinessName {
        &self.name
    }

    #[must_use]
    pub const fn profile(&self) -> &WelcomeProfile {
        &self.profile
    }

    #[must_use]
    pub const fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }

    #[must_use]
    pub const fn updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }

    #[must_use]
    pub const fn has_completed_welcome(&self) -> bool {
        self.profile.is_complete()
    }

    pub fn rename(&mut self, name: BusinessName, renamed_at: DateTime<Utc>) {
        self.name = name;
        self.updated_at = renamed_at;
    }

    pub fn update_profile(&mut self, profile: WelcomeProfile, updated_at: DateTime<Utc>) {
        self.profile = profile;
        self.updated_at = updated_at;
    }
}
