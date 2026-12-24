use std::sync::Arc;
use std::time::Duration;

use pandu_application::area::MapCatalog;

use super::document_slot::DocumentSlot;
use super::dto::{AreaFeatureCollection, PointFeatureCollection};
use super::static_document::StaticDocument;
use crate::problem::ApiError;

pub const DOCUMENT_TIME_TO_LIVE: Duration = Duration::from_mins(10);

pub struct MapDocuments {
    catalog: Arc<dyn MapCatalog>,
    time_to_live: Duration,
    points: DocumentSlot,
    areas: DocumentSlot,
}

fn empty(dataset: &str) -> ApiError {
    tracing::warn!(dataset, "data peta kosong, tabel belum terisi");
    ApiError::Unavailable
}

impl MapDocuments {
    #[must_use]
    pub fn new(catalog: Arc<dyn MapCatalog>) -> Self {
        Self::with_ttl(catalog, DOCUMENT_TIME_TO_LIVE)
    }

    #[must_use]
    pub fn with_ttl(catalog: Arc<dyn MapCatalog>, time_to_live: Duration) -> Self {
        Self {
            catalog,
            time_to_live,
            points: DocumentSlot::default(),
            areas: DocumentSlot::default(),
        }
    }

    pub async fn points(&self) -> Result<Arc<StaticDocument>, ApiError> {
        self.points
            .get_or_build(self.time_to_live, || async {
                let points = self.catalog.points().await?;
                if points.fnb_points.is_empty() && points.crowd_pullers.is_empty() {
                    return Err(empty("points"));
                }
                StaticDocument::json(&PointFeatureCollection::from(&points))
            })
            .await
    }

    pub async fn areas(&self) -> Result<Arc<StaticDocument>, ApiError> {
        self.areas
            .get_or_build(self.time_to_live, || async {
                let shapes = self.catalog.shapes().await?;
                if shapes.is_empty() {
                    return Err(empty("areas"));
                }
                StaticDocument::json(&AreaFeatureCollection::from(shapes.as_slice()))
            })
            .await
    }
}
