use pandu_application::area::{AreaError, MapCatalog, MapUseCases};
use pandu_domain::StorageError;
use pandu_testkit::{
    FakeAreaShapeRepository, FakeMapPointRepository, sample_map_points, thirty_square_shapes,
};

fn catalog() -> (
    MapUseCases<FakeMapPointRepository, FakeAreaShapeRepository>,
    FakeMapPointRepository,
    FakeAreaShapeRepository,
) {
    let points = FakeMapPointRepository::default().with_points(sample_map_points());
    let shapes = FakeAreaShapeRepository::default().with_shapes(thirty_square_shapes());
    (
        MapUseCases::new(points.clone(), shapes.clone()),
        points,
        shapes,
    )
}

#[tokio::test]
async fn points_and_shapes_answer_through_the_trait_object() {
    let (catalog, ..) = catalog();
    let catalog: &dyn MapCatalog = &catalog;

    assert_eq!(catalog.points().await.unwrap(), sample_map_points());
    assert_eq!(catalog.shapes().await.unwrap().len(), 30);
}

#[tokio::test]
async fn the_two_stores_are_read_independently() {
    let (catalog, points, shapes) = catalog();

    catalog.points().await.unwrap();

    assert_eq!(points.list_calls(), 1);
    assert_eq!(shapes.list_calls(), 0);
}

#[tokio::test]
async fn store_errors_pass_through_as_infrastructure_errors() {
    let (catalog, points, shapes) = catalog();
    points.fail_next_with(StorageError::Unavailable);
    shapes.fail_next_with(StorageError::Corrupt("rusak".to_owned()));

    assert_eq!(
        catalog.points().await,
        Err(AreaError::Infrastructure(StorageError::Unavailable))
    );
    assert!(matches!(
        catalog.shapes().await,
        Err(AreaError::Infrastructure(StorageError::Corrupt(_)))
    ));
}
