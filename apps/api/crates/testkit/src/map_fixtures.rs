use pandu_domain::area::{
    AreaGeometry, AreaShape, CrowdPuller, CrowdPullerKind, FnbCategory, FnbPoint, MapPoints,
};

const ORIGIN_LON: f64 = 107.6;
const ORIGIN_LAT: f64 = -6.9;
const STEP_DEGREES: f64 = 0.001;

#[must_use]
pub fn fnb_point(category: FnbCategory, name: &str, step: u32) -> FnbPoint {
    FnbPoint {
        category,
        name: name.to_owned(),
        lon: ORIGIN_LON + f64::from(step) * STEP_DEGREES,
        lat: ORIGIN_LAT,
    }
}

#[must_use]
pub fn crowd_puller(kind: CrowdPullerKind, name: &str, step: u32) -> CrowdPuller {
    CrowdPuller {
        kind,
        name: name.to_owned(),
        lon: ORIGIN_LON,
        lat: ORIGIN_LAT + f64::from(step) * STEP_DEGREES,
    }
}

#[must_use]
pub fn sample_map_points() -> MapPoints {
    MapPoints {
        fnb_points: vec![
            fnb_point(FnbCategory::Cafe, "Kopi Satu", 1),
            fnb_point(FnbCategory::Restaurant, "Warung Dua", 2),
            fnb_point(FnbCategory::Snack, "Jajan Tiga", 3),
        ],
        crowd_pullers: vec![
            crowd_puller(CrowdPullerKind::Campus, "Kampus Satu", 1),
            crowd_puller(CrowdPullerKind::Mall, "Mal Dua", 2),
        ],
    }
}

#[must_use]
pub fn square_shape(id: i16, name: &str) -> AreaShape {
    let west = ORIGIN_LON + f64::from(id) * STEP_DEGREES;
    let east = west + STEP_DEGREES;
    let south = ORIGIN_LAT;
    let north = ORIGIN_LAT + STEP_DEGREES;
    AreaShape {
        id,
        name: name.to_owned(),
        geometry: AreaGeometry::Polygon(vec![vec![
            [west, south],
            [east, south],
            [east, north],
            [west, north],
            [west, south],
        ]]),
    }
}

#[must_use]
pub fn thirty_square_shapes() -> Vec<AreaShape> {
    (1..=crate::THIRTY)
        .map(|id| square_shape(id, &format!("Area {id:02}")))
        .collect()
}
