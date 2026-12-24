use serde::Deserialize;
use utoipa::ToSchema;

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RegisterRequest {
    #[serde(default)]
    #[schema(required = true, example = "Rani Lestari")]
    pub name: String,
    #[serde(default)]
    #[schema(required = true, example = "rani@kopisenja.id")]
    pub email: String,
    #[serde(default)]
    #[schema(
        required = true,
        example = "kata-sandi-panjang",
        min_length = 12,
        max_length = 128
    )]
    pub password: String,
    #[serde(default)]
    #[schema(required = true, example = "Kopi Senja")]
    pub business_name: String,
}

#[derive(Deserialize, ToSchema)]
pub struct LoginRequest {
    #[serde(default)]
    #[schema(required = true, example = "rani@kopisenja.id")]
    pub email: String,
    #[serde(default)]
    #[schema(required = true, example = "kata-sandi-panjang")]
    pub password: String,
}

#[derive(Deserialize, ToSchema)]
pub struct ForgotPasswordRequest {
    #[serde(default)]
    #[schema(required = true, example = "rani@kopisenja.id")]
    pub email: String,
}

#[derive(Deserialize, ToSchema)]
pub struct ResetPasswordRequest {
    #[serde(default)]
    #[schema(
        required = true,
        example = "q3Zk0y8mY5nB1cR7vH2sT9wLxA4dE6fGhJ-uIoP_NMw",
        min_length = 43,
        max_length = 43
    )]
    pub token: String,
    #[serde(default)]
    #[schema(
        required = true,
        example = "kata-sandi-baru-panjang",
        min_length = 12,
        max_length = 128
    )]
    pub password: String,
}
