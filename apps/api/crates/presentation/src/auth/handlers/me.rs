use axum::{Extension, Json, extract::State};
use pandu_application::auth::AuthenticatedOwner;
use tracing::instrument;

use crate::auth::dto::{CurrentUserEnvelope, CurrentUserResponse};
use crate::auth::examples;
use crate::problem::{ApiError, ForbiddenResponse, ServiceErrorResponses, UnauthorizedResponse};
use crate::state::AppState;

#[utoipa::path(
    get,
    path = "/auth/me",
    operation_id = "getCurrentUser",
    tag = "auth",
    summary = "Pengguna yang sedang masuk",
    description = "Mengembalikan pengguna, ringkasan usahanya, dan `onboarded` (sudah menjawab tiga pertanyaan sambutan atau belum). Dipakai web untuk memutuskan layar sambutan atau dashboard.",
    security(("cookieAuth" = [])),
    responses(
        (
            status = 200,
            description = "Pengguna yang sedang masuk.",
            body = CurrentUserEnvelope,
            example = json!(examples::current_user())
        ),
        UnauthorizedResponse,
        ForbiddenResponse,
        ServiceErrorResponses
    )
)]
#[instrument(skip_all, fields(user_id = %owner.user_id))]
pub async fn me(
    State(state): State<AppState>,
    Extension(owner): Extension<AuthenticatedOwner>,
) -> Result<Json<CurrentUserEnvelope>, ApiError> {
    let current = state.auth.current_user(&owner).await?;
    Ok(Json(CurrentUserEnvelope {
        data: CurrentUserResponse::from(&current),
    }))
}
