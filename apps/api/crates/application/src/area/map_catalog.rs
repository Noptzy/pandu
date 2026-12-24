use pandu_domain::area::{AreaShape, AreaShapeRepository, MapPointRepository, MapPoints};

use crate::area::AreaFuture;
use crate::area::{ListAreaShapesUseCase, ListMapPointsUseCase};

pub trait MapCatalog: Send + Sync {
    fn points(&self) -> AreaFuture<'_, MapPoints>;

    fn shapes(&self) -> AreaFuture<'_, Vec<AreaShape>>;
}

pub struct MapUseCases<P, S> {
    points: ListMapPointsUseCase<P>,
    shapes: ListAreaShapesUseCase<S>,
}

impl<P: MapPointRepository, S: AreaShapeRepository> MapUseCases<P, S> {
    pub const fn new(points: P, shapes: S) -> Self {
        Self {
            points: ListMapPointsUseCase::new(points),
            shapes: ListAreaShapesUseCase::new(shapes),
        }
    }
}

impl<P: MapPointRepository, S: AreaShapeRepository> MapCatalog for MapUseCases<P, S> {
    fn points(&self) -> AreaFuture<'_, MapPoints> {
        Box::pin(self.points.execute())
    }

    fn shapes(&self) -> AreaFuture<'_, Vec<AreaShape>> {
        Box::pin(self.shapes.execute())
    }
}
