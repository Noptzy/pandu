use pandu_infrastructure::db::entities::{crowd_puller, fnb_point};
use sea_orm::ActiveValue::Set;
use sea_orm::{ActiveModelTrait, EntityTrait, IntoActiveModel};

use crate::seed_model::PointSeed;

pub trait PointTable: EntityTrait<Model: IntoActiveModel<<Self as PointTable>::Row>> {
    type Row: ActiveModelTrait<Entity = Self> + Send;

    const ID: Self::Column;
    const PLACE: [Self::Column; 4];

    fn row(point: &PointSeed) -> Self::Row;
}

impl PointTable for fnb_point::Entity {
    type Row = fnb_point::ActiveModel;

    const ID: Self::Column = fnb_point::Column::Id;
    const PLACE: [Self::Column; 4] = [
        fnb_point::Column::Category,
        fnb_point::Column::Name,
        fnb_point::Column::Lon,
        fnb_point::Column::Lat,
    ];

    fn row(point: &PointSeed) -> Self::Row {
        fnb_point::ActiveModel {
            category: Set(point.label.clone()),
            name: Set(point.name.clone()),
            lon: Set(point.lon),
            lat: Set(point.lat),
            ..Default::default()
        }
    }
}

impl PointTable for crowd_puller::Entity {
    type Row = crowd_puller::ActiveModel;

    const ID: Self::Column = crowd_puller::Column::Id;
    const PLACE: [Self::Column; 4] = [
        crowd_puller::Column::Kind,
        crowd_puller::Column::Name,
        crowd_puller::Column::Lon,
        crowd_puller::Column::Lat,
    ];

    fn row(point: &PointSeed) -> Self::Row {
        crowd_puller::ActiveModel {
            kind: Set(point.label.clone()),
            name: Set(point.name.clone()),
            lon: Set(point.lon),
            lat: Set(point.lat),
            ..Default::default()
        }
    }
}
