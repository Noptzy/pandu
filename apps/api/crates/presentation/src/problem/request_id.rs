use axum::{extract::Request, middleware::Next, response::Response};

use crate::request_span::REQUEST_ID_HEADER;

tokio::task_local! {
    static CURRENT_REQUEST_ID: String;
}

#[must_use]
pub fn current() -> Option<String> {
    CURRENT_REQUEST_ID.try_with(Clone::clone).ok()
}

pub fn carried<T>(work: impl Future<Output = T>) -> impl Future<Output = T> {
    let request_id = current();
    async move {
        match request_id {
            Some(request_id) => CURRENT_REQUEST_ID.scope(request_id, work).await,
            None => work.await,
        }
    }
}

pub async fn scope(request: Request, next: Next) -> Response {
    let request_id = request
        .headers()
        .get(REQUEST_ID_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    match request_id {
        Some(request_id) => {
            CURRENT_REQUEST_ID
                .scope(request_id, next.run(request))
                .await
        }
        None => next.run(request).await,
    }
}
