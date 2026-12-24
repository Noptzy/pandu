use pandu_domain::area::{CrowdPuller, CrowdPullerKind, FnbCategory, FnbPoint, MapPoints};
use serde::Serialize;
use utoipa::ToSchema;

use super::markers::{FeatureCollectionType, FeatureType, PointType};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum PointLayer {
    Fnb,
    CrowdPuller,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum PointKind {
    Cafe,
    Restaurant,
    Snack,
    Campus,
    Office,
    Mall,
    School,
}

#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct PointGeometry {
    #[serde(rename = "type")]
    pub geometry_type: PointType,
    #[schema(example = json!([107.58116, -6.88694]))]
    pub coordinates: [f64; 2],
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct PointProperties {
    pub layer: PointLayer,
    pub kind: PointKind,
    #[schema(example = "Terazza")]
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct PointFeature {
    #[serde(rename = "type")]
    pub feature_type: FeatureType,
    pub geometry: PointGeometry,
    pub properties: PointProperties,
}

#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct PointFeatureCollection {
    #[serde(rename = "type")]
    pub collection_type: FeatureCollectionType,
    pub features: Vec<PointFeature>,
}

const fn fnb_kind(category: FnbCategory) -> PointKind {
    match category {
        FnbCategory::Cafe => PointKind::Cafe,
        FnbCategory::Restaurant => PointKind::Restaurant,
        FnbCategory::Snack => PointKind::Snack,
    }
}

const fn puller_kind(kind: CrowdPullerKind) -> PointKind {
    match kind {
        CrowdPullerKind::Campus => PointKind::Campus,
        CrowdPullerKind::Office => PointKind::Office,
        CrowdPullerKind::Mall => PointKind::Mall,
        CrowdPullerKind::School => PointKind::School,
    }
}

fn feature(layer: PointLayer, kind: PointKind, name: &str, lon: f64, lat: f64) -> PointFeature {
    PointFeature {
        feature_type: FeatureType::Feature,
        geometry: PointGeometry {
            geometry_type: PointType::Point,
            coordinates: [lon, lat],
        },
        properties: PointProperties {
            layer,
            kind,
            name: name.to_owned(),
        },
    }
}

fn fnb_feature(point: &FnbPoint) -> PointFeature {
    feature(
        PointLayer::Fnb,
        fnb_kind(point.category),
        &point.name,
        point.lon,
        point.lat,
    )
}

fn puller_feature(puller: &CrowdPuller) -> PointFeature {
    feature(
        PointLayer::CrowdPuller,
        puller_kind(puller.kind),
        &puller.name,
        puller.lon,
        puller.lat,
    )
}

impl From<&MapPoints> for PointFeatureCollection {
    fn from(points: &MapPoints) -> Self {
        Self {
            collection_type: FeatureCollectionType::FeatureCollection,
            features: points
                .fnb_points
                .iter()
                .map(fnb_feature)
                .chain(points.crowd_pullers.iter().map(puller_feature))
                .collect(),
        }
    }
}
