use axum_test::TestRequest;
use pandu_testkit::auth_server::ORIGIN;

pub fn signed(request: TestRequest, cookie: String) -> TestRequest {
    request
        .add_header("cookie", cookie)
        .add_header("origin", ORIGIN)
        .content_type("application/json")
}
