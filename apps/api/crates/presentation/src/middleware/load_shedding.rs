use std::sync::Arc;

use axum::{
    extract::{Request, State},
    middleware::Next,
    response::{IntoResponse, Response},
};
use tokio::sync::Semaphore;

use crate::problem::ApiError;

pub const MAX_IN_FLIGHT: usize = 128;
const LIVENESS_PATH: &str = "/api/health";

#[derive(Clone)]
pub struct LoadShedder {
    slots: Arc<Semaphore>,
}

impl LoadShedder {
    #[must_use]
    pub fn new(max_in_flight: usize) -> Self {
        Self {
            slots: Arc::new(Semaphore::new(max_in_flight)),
        }
    }
}

pub async fn shed_load(
    State(shedder): State<LoadShedder>,
    request: Request,
    next: Next,
) -> Response {
    if request.uri().path() == LIVENESS_PATH {
        return next.run(request).await;
    }
    let Ok(_slot) = shedder.slots.try_acquire() else {
        tracing::warn!("server is full, request refused");
        return ApiError::Unavailable.into_response();
    };
    next.run(request).await
}
