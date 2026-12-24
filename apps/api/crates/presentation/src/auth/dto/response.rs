use pandu_application::auth::CurrentUser;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UserResponse {
    pub id: Uuid,
    #[schema(example = "Rani Lestari")]
    pub name: String,
    #[schema(example = "Rani")]
    pub first_name: String,
    #[schema(example = "rani@kopisenja.id")]
    pub email: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct BusinessSummaryResponse {
    pub id: Uuid,
    #[schema(example = "Kopi Senja")]
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct CurrentUserResponse {
    pub user: UserResponse,
    pub business: BusinessSummaryResponse,
    pub onboarded: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct CurrentUserEnvelope {
    pub data: CurrentUserResponse,
}

impl From<&CurrentUser> for CurrentUserResponse {
    fn from(current: &CurrentUser) -> Self {
        Self {
            user: UserResponse {
                id: current.id,
                name: current.name.clone(),
                first_name: current.first_name.clone(),
                email: current.email.clone(),
            },
            business: BusinessSummaryResponse {
                id: current.business.id,
                name: current.business.name.clone(),
            },
            onboarded: current.onboarded(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
pub struct AcceptedResponse {
    #[schema(example = true)]
    pub accepted: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
pub struct AcceptedEnvelope {
    pub data: AcceptedResponse,
}

impl AcceptedEnvelope {
    #[must_use]
    pub const fn accepted() -> Self {
        Self {
            data: AcceptedResponse { accepted: true },
        }
    }
}
