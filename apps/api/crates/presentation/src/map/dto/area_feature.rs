use pandu_domain::area::{AreaGeometry, AreaShape};
use serde::Serialize;
use utoipa::ToSchema;

use super::markers::{FeatureCollectionType, FeatureType};

#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
#[serde(tag = "type")]
pub enum AreaGeometryResponse {
    Polygon {
        coordinates: Vec<Vec<[f64; 2]>>,
    },
    MultiPolygon {
        coordinates: Vec<Vec<Vec<[f64; 2]>>>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct AreaProperties {
    #[schema(example = 15, minimum = 0)]
    pub id: i16,
    #[schema(example = "Kiaracondong")]
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct AreaFeature {
    #[serde(rename = "type")]
    pub feature_type: FeatureType,
    #[schema(example = 15, minimum = 0)]
    pub id: i16,
    pub geometry: AreaGeometryResponse,
    pub properties: AreaProperties,
}

#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct AreaFeatureCollection {
    #[serde(rename = "type")]
    pub collection_type: FeatureCollectionType,
    pub features: Vec<AreaFeature>,
}

impl From<&AreaGeometry> for AreaGeometryResponse {
    fn from(geometry: &AreaGeometry) -> Self {
        match geometry {
            AreaGeometry::Polygon(rings) => Self::Polygon {
                coordinates: rings.clone(),
            },
            AreaGeometry::MultiPolygon(polygons) => Self::MultiPolygon {
                coordinates: polygons.clone(),
            },
        }
    }
}

impl From<&AreaShape> for AreaFeature {
    fn from(shape: &AreaShape) -> Self {
        Self {
            feature_type: FeatureType::Feature,
            id: shape.id,
            geometry: (&shape.geometry).into(),
            properties: AreaProperties {
                id: shape.id,
                name: shape.name.clone(),
            },
        }
    }
}

impl From<&[AreaShape]> for AreaFeatureCollection {
    fn from(shapes: &[AreaShape]) -> Self {
        Self {
            collection_type: FeatureCollectionType::FeatureCollection,
            features: shapes.iter().map(AreaFeature::from).collect(),
        }
    }
}
