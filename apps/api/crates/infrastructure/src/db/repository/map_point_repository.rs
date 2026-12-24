use pandu_domain::StorageError;
use pandu_domain::area::{MapPointRepository, MapPoints};
use sea_orm::{DatabaseConnection, EntityTrait, QueryOrder};

use super::map_point_mapper::{to_crowd_puller, to_fnb_point};
use super::map_point_rows::{CrowdPullerRow, FnbPointRow};
use crate::db::entities::{crowd_puller, fnb_point};
use crate::db::map_db_err::map_db_err;

#[derive(Clone)]
pub struct SeaOrmMapPointRepository {
    db: DatabaseConnection,
}

impl SeaOrmMapPointRepository {
    #[must_use]
    pub const fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

impl MapPointRepository for SeaOrmMapPointRepository {
    async fn list(&self) -> Result<MapPoints, StorageError> {
        let fnb_rows = fnb_point::Entity::find()
            .order_by_asc(fnb_point::Column::Id)
            .into_partial_model::<FnbPointRow>()
            .all(&self.db)
            .await
            .map_err(|error| map_db_err(&error))?;
        let puller_rows = crowd_puller::Entity::find()
            .order_by_asc(crowd_puller::Column::Id)
            .into_partial_model::<CrowdPullerRow>()
            .all(&self.db)
            .await
            .map_err(|error| map_db_err(&error))?;
        Ok(MapPoints {
            fnb_points: fnb_rows
                .into_iter()
                .map(to_fnb_point)
                .collect::<Result<_, _>>()?,
            crowd_pullers: puller_rows
                .into_iter()
                .map(to_crowd_puller)
                .collect::<Result<_, _>>()?,
        })
    }
}
