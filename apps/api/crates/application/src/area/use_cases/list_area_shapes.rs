use pandu_domain::area::{AreaShape, AreaShapeRepository};

use crate::area::error::AreaError;

pub struct ListAreaShapesUseCase<S> {
    shapes: S,
}

impl<S: AreaShapeRepository> ListAreaShapesUseCase<S> {
    pub const fn new(shapes: S) -> Self {
        Self { shapes }
    }

    pub async fn execute(&self) -> Result<Vec<AreaShape>, AreaError> {
        Ok(self.shapes.list().await?)
    }
}
