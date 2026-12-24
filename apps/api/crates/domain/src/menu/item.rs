use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::fields::MenuFields;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuItem {
    pub id: Uuid,
    pub business_id: Uuid,
    pub fields: MenuFields,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl MenuItem {
    #[must_use]
    pub const fn create(
        id: Uuid,
        business_id: Uuid,
        fields: MenuFields,
        now: DateTime<Utc>,
    ) -> Self {
        Self {
            id,
            business_id,
            fields,
            created_at: now,
            updated_at: now,
        }
    }

    #[must_use]
    pub fn changed(&self, fields: MenuFields, now: DateTime<Utc>) -> Self {
        Self {
            fields,
            updated_at: now,
            ..self.clone()
        }
    }
}
