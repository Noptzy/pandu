use axum_test::TestRequest;
use pandu_testkit::auth_server::{AuthFixture, owner_cookie};

pub fn read(fixture: &AuthFixture, url: &str) -> TestRequest {
    fixture.server.get(url).add_header("cookie", owner_cookie())
}
