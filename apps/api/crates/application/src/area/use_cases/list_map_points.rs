use pandu_domain::area::{MapPointRepository, MapPoints};

use crate::area::error::AreaError;

pub struct ListMapPointsUseCase<P> {
    points: P,
}

impl<P: MapPointRepository> ListMapPointsUseCase<P> {
    pub const fn new(points: P) -> Self {
        Self { points }
    }

    pub async fn execute(&self) -> Result<MapPoints, AreaError> {
        Ok(self.points.list().await?)
    }
}
