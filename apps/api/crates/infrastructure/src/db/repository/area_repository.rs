use std::collections::HashMap;

use pandu_domain::StorageError;
use pandu_domain::area::Profile;
use pandu_domain::area::{AreaRecord, AreaRepository};
use sea_orm::{ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder};

use super::area_mapper::to_record;
use super::area_rows::{AreaRow, FactorRow};
use crate::db::entities::{area, area_factor};
use crate::db::map_db_err::map_db_err;

#[derive(Clone)]
pub struct SeaOrmAreaRepository {
    db: DatabaseConnection,
}

impl SeaOrmAreaRepository {
    #[must_use]
    pub const fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    async fn read_areas(&self) -> Result<Vec<AreaRow>, StorageError> {
        area::Entity::find()
            .order_by_asc(area::Column::Id)
            .into_partial_model::<AreaRow>()
            .all(&self.db)
            .await
            .map_err(|error| map_db_err(&error))
    }

    async fn read_factors(
        &self,
        profile: Profile,
    ) -> Result<HashMap<i16, FactorRow>, StorageError> {
        let rows = area_factor::Entity::find()
            .filter(area_factor::Column::Profile.eq(profile.as_str()))
            .into_partial_model::<FactorRow>()
            .all(&self.db)
            .await
            .map_err(|error| map_db_err(&error))?;
        Ok(rows.into_iter().map(|row| (row.area_id, row)).collect())
    }
}

impl AreaRepository for SeaOrmAreaRepository {
    async fn list(&self, profile: Profile) -> Result<Vec<AreaRecord>, StorageError> {
        let areas = self.read_areas().await?;
        let mut factors = self.read_factors(profile).await?;
        areas
            .into_iter()
            .map(|area| {
                let factor = factors.remove(&area.id).ok_or_else(|| {
                    StorageError::Corrupt(format!(
                        "area {} tanpa faktor profil {}",
                        area.id,
                        profile.as_str()
                    ))
                })?;
                to_record(area, factor)
            })
            .collect()
    }
}
