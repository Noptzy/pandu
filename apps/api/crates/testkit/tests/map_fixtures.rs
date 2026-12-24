use pandu_domain::area::{AreaGeometry, CrowdPullerKind, FnbCategory};
use pandu_testkit::{
    crowd_puller, fnb_point, sample_map_points, square_shape, thirty_square_shapes,
};

#[test]
fn points_at_different_steps_have_different_positions() {
    let first = fnb_point(FnbCategory::Cafe, "A", 1);
    let second = fnb_point(FnbCategory::Cafe, "A", 2);
    assert!(second.lon > first.lon);
    assert!((second.lat - first.lat).abs() < f64::EPSILON);
}

#[test]
fn crowd_pullers_move_along_the_latitude() {
    let first = crowd_puller(CrowdPullerKind::Mall, "A", 1);
    let second = crowd_puller(CrowdPullerKind::Mall, "A", 2);
    assert!(second.lat > first.lat);
    assert!((second.lon - first.lon).abs() < f64::EPSILON);
}

#[test]
fn the_sample_has_three_food_points_and_two_pullers() {
    let points = sample_map_points();
    assert_eq!(points.fnb_points.len(), 3);
    assert_eq!(points.crowd_pullers.len(), 2);
}

#[test]
fn a_square_is_one_closed_ring_of_five_positions() {
    let shape = square_shape(7, "Tujuh");
    let AreaGeometry::Polygon(rings) = shape.geometry else {
        panic!("a square is a polygon");
    };
    assert_eq!(rings.len(), 1);
    assert_eq!(rings[0].len(), 5);
    assert_eq!(rings[0].first(), rings[0].last());
}

#[test]
fn thirty_shapes_have_ids_one_to_thirty_and_distinct_names() {
    let shapes = thirty_square_shapes();
    let ids: Vec<i16> = shapes.iter().map(|shape| shape.id).collect();
    assert_eq!(ids, (1..=30).collect::<Vec<i16>>());
    let mut names: Vec<&str> = shapes.iter().map(|shape| shape.name.as_str()).collect();
    names.dedup();
    assert_eq!(names.len(), 30);
}
