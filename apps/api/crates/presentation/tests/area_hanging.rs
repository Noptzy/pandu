use std::sync::Arc;

use axum::http::StatusCode;
use axum_test::TestServer;
use pandu_application::area::AreaUseCases;
use pandu_domain::StorageError;
use pandu_domain::area::{AreaRecord, AreaRepository, Profile};
use pandu_presentation::build_router;
use pandu_testkit::{FakeScoreCache, FakeServices};
use serde_json::Value;

#[derive(Clone)]
struct HangingRepository;

impl AreaRepository for HangingRepository {
    fn list(
        &self,
        _profile: Profile,
    ) -> impl Future<Output = Result<Vec<AreaRecord>, StorageError>> + Send {
        std::future::pending()
    }
}

fn server() -> TestServer {
    let services = FakeServices::default();
    let mut use_cases = services.use_cases();
    use_cases.areas = Arc::new(AreaUseCases::new(
        HangingRepository,
        FakeScoreCache::default(),
    ));
    TestServer::new(build_router(services.state_of(use_cases)))
}

#[tokio::test(start_paused = true)]
async fn a_hanging_repository_ends_as_a_503_problem_on_every_area_route() {
    let server = server();

    for url in [
        "/api/areas?profile=coffee",
        "/api/areas/1?profile=coffee",
        "/api/areas/compare?ids=1,2&profile=coffee",
    ] {
        let response = server.get(url).await;

        response.assert_status(StatusCode::SERVICE_UNAVAILABLE);
        response.assert_header("content-type", "application/problem+json");
        assert_eq!(response.json::<Value>()["code"], "UNAVAILABLE", "{url}");
        assert!(response.maybe_header("retry-after").is_some(), "{url}");
    }
}
