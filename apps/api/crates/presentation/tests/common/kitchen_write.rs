use axum_test::TestRequest;
use pandu_testkit::auth_server::{ORIGIN, owner_cookie};

pub fn write(request: TestRequest) -> TestRequest {
    request
        .add_header("cookie", owner_cookie())
        .add_header("origin", ORIGIN)
        .content_type("application/json")
}
