use axum_test::TestServer;
use pandu_domain::area::Profile;
use pandu_presentation::build_router;
use pandu_testkit::{
    FakeAreaRepository, FakeAreaShapeRepository, FakeMapPointRepository, FakeScoreCache,
    FakeServices, sample_map_points, thirty_area_records, thirty_square_shapes,
};

pub type Fakes = (
    FakeAreaRepository,
    FakeScoreCache,
    FakeMapPointRepository,
    FakeAreaShapeRepository,
);

pub fn fixture(expose_docs: bool) -> (TestServer, Fakes) {
    let areas = FakeAreaRepository::default()
        .with_records(Profile::Coffee, thirty_area_records())
        .with_records(Profile::Eatery, thirty_area_records());
    let cache = FakeScoreCache::default();
    let points = FakeMapPointRepository::default().with_points(sample_map_points());
    let shapes = FakeAreaShapeRepository::default().with_shapes(thirty_square_shapes());
    let state = FakeServices {
        expose_docs,
        areas: areas.clone(),
        cache: cache.clone(),
        points: points.clone(),
        shapes: shapes.clone(),
        ..FakeServices::default()
    }
    .state();
    (
        TestServer::new(build_router(state)),
        (areas, cache, points, shapes),
    )
}
