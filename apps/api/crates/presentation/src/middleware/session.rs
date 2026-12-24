use std::sync::Arc;

use axum::{
    Extension,
    extract::Request,
    http::{HeaderMap, Method},
    middleware::Next,
    response::Response,
};
use pandu_application::auth::{AuthCatalog, AuthError, AuthenticatedOwner};

use super::mutation_guard::changes_nothing;
use crate::auth::cookie::read_session_tokens;
use crate::problem::ApiError;

#[derive(Clone)]
pub struct Sessions(pub Arc<dyn AuthCatalog>);

impl Sessions {
    pub async fn owner(
        &self,
        method: &Method,
        headers: &HeaderMap,
    ) -> Result<Option<AuthenticatedOwner>, AuthError> {
        let reading = changes_nothing(method);
        for token in read_session_tokens(headers) {
            let outcome = if reading {
                self.0.peek(&token).await
            } else {
                self.0.authenticate(&token).await
            };
            match outcome {
                Err(AuthError::Unauthenticated) => {}
                other => return other.map(Some),
            }
        }
        Ok(None)
    }
}

pub async fn require_owner(
    Extension(sessions): Extension<Sessions>,
    mut request: Request,
    next: Next,
) -> Result<Response, ApiError> {
    let owner = sessions
        .owner(request.method(), request.headers())
        .await?
        .ok_or(ApiError::Unauthenticated)?;
    request.extensions_mut().insert(owner);
    Ok(next.run(request).await)
}
