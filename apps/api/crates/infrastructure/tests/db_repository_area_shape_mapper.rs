use pandu_domain::StorageError;
use pandu_domain::area::AreaGeometry;
use pandu_infrastructure::db::repository::area_shape_mapper::to_shape;
use pandu_infrastructure::db::repository::area_shape_rows::AreaShapeRow;
use serde_json::{Value, json};

fn row(geometry: Value) -> AreaShapeRow {
    AreaShapeRow {
        id: 7,
        name: "Tujuh".to_owned(),
        geometry,
    }
}

fn ring() -> Value {
    json!([[107.0, -6.0], [107.1, -6.0], [107.1, -6.1], [107.0, -6.0]])
}

fn is_corrupt(geometry: Value) -> bool {
    matches!(to_shape(row(geometry)), Err(StorageError::Corrupt(_)))
}

#[test]
fn a_polygon_keeps_its_rings_and_identity() {
    let shape = to_shape(row(json!({ "type": "Polygon", "coordinates": [ring()] })))
        .expect("valid polygon");
    assert_eq!((shape.id, shape.name.as_str()), (7, "Tujuh"));
    let AreaGeometry::Polygon(rings) = shape.geometry else {
        panic!("polygon expected");
    };
    assert_eq!(rings.len(), 1);
    assert_eq!(rings[0][1], [107.1, -6.0]);
}

#[test]
fn a_multipolygon_keeps_every_polygon() {
    let shape = to_shape(row(
        json!({ "type": "MultiPolygon", "coordinates": [[ring()], [ring(), ring()]] }),
    ))
    .expect("valid multipolygon");
    let AreaGeometry::MultiPolygon(polygons) = shape.geometry else {
        panic!("multipolygon expected");
    };
    assert_eq!(polygons.len(), 2);
    assert_eq!(polygons[1].len(), 2);
}

#[test]
fn extra_members_such_as_a_bbox_are_ignored() {
    let geometry = json!({ "type": "Polygon", "coordinates": [ring()], "bbox": [1, 2, 3, 4] });
    assert!(to_shape(row(geometry)).is_ok());
}

#[test]
fn other_geometry_types_are_corrupt() {
    assert!(is_corrupt(
        json!({ "type": "Point", "coordinates": [107.0, -6.0] })
    ));
    assert!(is_corrupt(
        json!({ "type": "LineString", "coordinates": [[1, 2], [3, 4]] })
    ));
}

#[test]
fn a_missing_or_non_text_type_is_corrupt() {
    assert!(is_corrupt(json!({ "coordinates": [ring()] })));
    assert!(is_corrupt(json!({ "type": 5, "coordinates": [ring()] })));
    assert!(is_corrupt(json!({})));
    assert!(is_corrupt(json!(null)));
    assert!(is_corrupt(json!("Polygon")));
}

#[test]
fn malformed_coordinates_are_corrupt() {
    assert!(is_corrupt(json!({ "type": "Polygon", "coordinates": "x" })));
    assert!(is_corrupt(
        json!({ "type": "Polygon", "coordinates": [[["a", "b"]]] })
    ));
    assert!(is_corrupt(
        json!({ "type": "Polygon", "coordinates": [[[1, 2, 3]]] })
    ));
    assert!(is_corrupt(
        json!({ "type": "Polygon", "coordinates": [[[1.0]]] })
    ));
}

#[test]
fn empty_rings_and_polygons_are_corrupt() {
    assert!(is_corrupt(json!({ "type": "Polygon", "coordinates": [] })));
    assert!(is_corrupt(
        json!({ "type": "Polygon", "coordinates": [[]] })
    ));
    assert!(is_corrupt(
        json!({ "type": "MultiPolygon", "coordinates": [] })
    ));
    assert!(is_corrupt(
        json!({ "type": "MultiPolygon", "coordinates": [[]] })
    ));
}

#[test]
fn a_ring_shorter_than_four_positions_is_corrupt() {
    let short = json!([[107.0, -6.0], [107.1, -6.0], [107.0, -6.0]]);
    assert!(is_corrupt(
        json!({ "type": "Polygon", "coordinates": [short] })
    ));
    assert!(is_corrupt(
        json!({ "type": "MultiPolygon", "coordinates": [[ring()], [short]] })
    ));
}

#[test]
fn the_error_names_the_area_but_never_dumps_the_geometry() {
    let Err(StorageError::Corrupt(reason)) = to_shape(row(
        json!({ "type": "Polygon", "coordinates": [[[1.5, 2.5]]] }),
    )) else {
        panic!("corrupt expected");
    };
    assert!(reason.contains('7'));
    assert!(!reason.contains("1.5"));
}
