#![cfg(feature = "integration")]

#[path = "common/seeded.rs"]
mod seeded;

use pandu_application::area::ListAreaShapesUseCase;
use pandu_domain::StorageError;
use pandu_domain::area::{AreaGeometry, AreaShapeRepository};
use pandu_infrastructure::db::repository::SeaOrmAreaShapeRepository;
use pandu_testkit::TestPostgres;
use sea_orm::ConnectionTrait;
use seeded::seeded_postgres;

async fn repository() -> (TestPostgres, SeaOrmAreaShapeRepository) {
    let postgres = seeded_postgres().await;
    let repository = SeaOrmAreaShapeRepository::new(postgres.connection.clone());
    (postgres, repository)
}

#[tokio::test]
async fn reads_thirty_polygons_in_id_order() {
    let (_postgres, repository) = repository().await;
    let shapes = repository.list().await.expect("lists");
    let ids: Vec<i16> = shapes.iter().map(|shape| shape.id).collect();
    assert_eq!(ids, (0..30).collect::<Vec<i16>>());
    assert!(
        shapes
            .iter()
            .all(|shape| matches!(shape.geometry, AreaGeometry::Polygon(_)))
    );
}

#[tokio::test]
async fn the_first_shape_is_sukasari_with_a_closed_ring_inside_bandung() {
    let (_postgres, repository) = repository().await;
    let shapes = repository.list().await.expect("lists");
    assert_eq!(shapes[0].name, "Sukasari");
    let AreaGeometry::Polygon(rings) = &shapes[0].geometry else {
        panic!("polygon expected");
    };
    assert_eq!(rings[0].first(), rings[0].last());
    assert!(rings[0].len() >= 4);
    for [lon, lat] in &rings[0] {
        assert!((107.4..=107.9).contains(lon) && (-7.1..=-6.7).contains(lat));
    }
}

#[tokio::test]
async fn an_empty_area_table_gives_an_empty_list() {
    let (postgres, repository) = repository().await;
    postgres
        .connection
        .execute_unprepared("DELETE FROM area")
        .await
        .expect("areas are deleted");
    assert_eq!(repository.list().await, Ok(Vec::new()));
}

#[tokio::test]
async fn one_broken_geometry_makes_the_whole_list_corrupt() {
    let (postgres, repository) = repository().await;
    postgres
        .connection
        .execute_unprepared(
            "UPDATE area SET geometry = '{\"type\":\"Point\",\"coordinates\":[1,2]}' WHERE id = 5",
        )
        .await
        .expect("geometry is replaced");
    assert!(matches!(
        repository.list().await,
        Err(StorageError::Corrupt(_))
    ));
}

#[tokio::test]
async fn a_closed_connection_is_unavailable_not_a_panic() {
    let (postgres, repository) = repository().await;
    postgres
        .connection
        .clone()
        .close()
        .await
        .expect("connection closes");
    assert_eq!(repository.list().await, Err(StorageError::Unavailable));
}

#[tokio::test]
async fn the_use_case_serves_the_real_shapes() {
    let (_postgres, repository) = repository().await;
    let shapes = ListAreaShapesUseCase::new(repository)
        .execute()
        .await
        .expect("lists");
    assert_eq!(shapes.len(), 30);
}
