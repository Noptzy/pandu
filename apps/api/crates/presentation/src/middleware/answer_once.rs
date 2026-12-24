use std::sync::Arc;

use axum::{
    Extension, RequestExt,
    body::{Body, to_bytes},
    extract::Request,
    http::{HeaderMap, HeaderName, HeaderValue, StatusCode, header::CONTENT_TYPE},
    middleware::Next,
    response::{IntoResponse, Response},
};
use pandu_application::auth::AuthenticatedOwner;
use pandu_application::idempotency::{IdempotencyCatalog, Turn};
use pandu_domain::ports::{KeptAnswer, RequestTicket};
use pandu_infrastructure::auth::digest::sha256_hex;
use tracing::Instrument;
use uuid::Uuid;

use super::mutation_guard::changes_nothing;
use crate::problem::{ApiError, FieldIssue, request_id};

pub const IDEMPOTENCY_KEY_HEADER: HeaderName = HeaderName::from_static("idempotency-key");
pub const IDEMPOTENCY_KEY_LOCATION: &str = "header.Idempotency-Key";

#[derive(Clone)]
pub struct Replays(pub Arc<dyn IdempotencyCatalog>);

pub async fn answer_once(
    Extension(Replays(replays)): Extension<Replays>,
    Extension(owner): Extension<AuthenticatedOwner>,
    request: Request,
    next: Next,
) -> Result<Response, ApiError> {
    if changes_nothing(request.method()) {
        return Ok(next.run(request).await);
    }
    let Some(key) = idempotency_key(request.headers())? else {
        return Ok(next.run(request).await);
    };
    let (request, request_hash) = fingerprinted(request).await?;
    let ticket = RequestTicket {
        business_id: owner.business_id,
        key,
        request_hash,
    };
    match replays.begin(&ticket).await? {
        Turn::Repeated(answer) => Ok(replayed(answer)),
        Turn::First => answered_even_if_the_caller_leaves(replays, ticket, request, next).await,
    }
}

fn idempotency_key(headers: &HeaderMap) -> Result<Option<Uuid>, ApiError> {
    let Some(value) = headers.get(IDEMPOTENCY_KEY_HEADER) else {
        return Ok(None);
    };
    value
        .to_str()
        .ok()
        .and_then(|text| Uuid::try_parse(text).ok())
        .map(Some)
        .ok_or_else(|| {
            ApiError::invalid(FieldIssue::new(
                IDEMPOTENCY_KEY_LOCATION,
                "IDEMPOTENCY_KEY_INVALID",
                "Kunci permintaan harus berupa UUID.",
            ))
        })
}

async fn fingerprinted(request: Request) -> Result<(Request, String), ApiError> {
    let (parts, body) = request.with_limited_body().into_parts();
    let body = to_bytes(body, usize::MAX)
        .await
        .map_err(|_| ApiError::PayloadTooLarge)?;
    let head = format!("{} {}\n", parts.method, parts.uri);
    let request_hash = sha256_hex([head.as_bytes(), body.as_ref()].concat());
    Ok((Request::from_parts(parts, Body::from(body)), request_hash))
}

async fn answered_even_if_the_caller_leaves(
    replays: Arc<dyn IdempotencyCatalog>,
    ticket: RequestTicket,
    request: Request,
    next: Next,
) -> Result<Response, ApiError> {
    let keeper = Arc::clone(&replays);
    let kept_ticket = ticket.clone();
    let work = async move {
        let response = next.run(request).await;
        settled(keeper.as_ref(), &kept_ticket, response).await
    };
    let task = tokio::spawn(request_id::carried(work).in_current_span());
    match task.await {
        Ok(response) => response,
        Err(failure) => {
            release(replays.as_ref(), &ticket).await;
            if failure.is_panic() {
                std::panic::resume_unwind(failure.into_panic());
            }
            Err(ApiError::Internal)
        }
    }
}

async fn settled(
    replays: &dyn IdempotencyCatalog,
    ticket: &RequestTicket,
    response: Response,
) -> Result<Response, ApiError> {
    if !response.status().is_success() {
        release(replays, ticket).await;
        return Ok(response);
    }
    let (parts, body) = response.into_parts();
    let body = to_bytes(body, usize::MAX)
        .await
        .map_err(|_| ApiError::Internal)?;
    let answer = KeptAnswer {
        status: parts.status.as_u16(),
        content_type: parts
            .headers
            .get(CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned),
        body: body.to_vec(),
    };
    if let Err(error) = replays.finish(ticket, &answer).await {
        tracing::error!(%error, "jawaban permintaan gagal disimpan");
    }
    Ok(Response::from_parts(parts, Body::from(body)))
}

async fn release(replays: &dyn IdempotencyCatalog, ticket: &RequestTicket) {
    if let Err(error) = replays.give_up(ticket).await {
        tracing::warn!(%error, "kunci permintaan belum dilepas");
    }
}

fn replayed(answer: KeptAnswer) -> Response {
    let Ok(status) = StatusCode::from_u16(answer.status) else {
        return ApiError::Internal.into_response();
    };
    let mut response = (status, Body::from(answer.body)).into_response();
    let content_type = answer
        .content_type
        .and_then(|value| HeaderValue::from_str(&value).ok());
    if let Some(content_type) = content_type {
        response.headers_mut().insert(CONTENT_TYPE, content_type);
    }
    response
}
