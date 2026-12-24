use pandu_domain::StorageError;
use pandu_domain::area::{AreaShape, AreaShapeRepository};
use sea_orm::{DatabaseConnection, EntityTrait, QueryOrder};

use super::area_shape_mapper::to_shape;
use super::area_shape_rows::AreaShapeRow;
use crate::db::entities::area;
use crate::db::map_db_err::map_db_err;

#[derive(Clone)]
pub struct SeaOrmAreaShapeRepository {
    db: DatabaseConnection,
}

impl SeaOrmAreaShapeRepository {
    #[must_use]
    pub const fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

impl AreaShapeRepository for SeaOrmAreaShapeRepository {
    async fn list(&self) -> Result<Vec<AreaShape>, StorageError> {
        let rows = area::Entity::find()
            .order_by_asc(area::Column::Id)
            .into_partial_model::<AreaShapeRow>()
            .all(&self.db)
            .await
            .map_err(|error| map_db_err(&error))?;
        rows.into_iter().map(to_shape).collect()
    }
}
