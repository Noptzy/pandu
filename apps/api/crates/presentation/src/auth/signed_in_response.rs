use axum::{
    Json,
    http::{StatusCode, header::SET_COOKIE},
    response::{IntoResponse, Response},
};
use pandu_application::auth::SignedIn;

use super::cookie::session_cookie;
use super::dto::{CurrentUserEnvelope, CurrentUserResponse};

pub fn signed_in_response(status: StatusCode, signed_in: &SignedIn, secure: bool) -> Response {
    (
        status,
        [(SET_COOKIE, session_cookie(&signed_in.token, secure))],
        Json(CurrentUserEnvelope {
            data: CurrentUserResponse::from(&signed_in.current),
        }),
    )
        .into_response()
}
