use pandu_application::business::{DeleteBusinessCommand, UpdateBusinessCommand};
use serde::Deserialize;
use utoipa::ToSchema;

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateBusinessRequest {
    #[serde(default)]
    #[schema(
        required = true,
        example = "Kopi Senja",
        min_length = 2,
        max_length = 80
    )]
    pub name: String,
    #[serde(default)]
    #[schema(required = true, example = "jalan", pattern = "^(baru|jalan|cabang)$")]
    pub stage: String,
    #[serde(default)]
    #[schema(
        required = true,
        nullable = true,
        example = 12,
        minimum = 0,
        maximum = 32767
    )]
    pub area_id: Option<i32>,
    #[serde(default)]
    #[schema(required = true, example = "kopi")]
    pub fnb_type: String,
    #[serde(default)]
    #[schema(required = true, example = json!(["mahasiswa", "pekerja_kantor"]))]
    pub customers: Vec<String>,
    #[serde(default)]
    #[schema(required = true, example = "menengah")]
    pub price_range: String,
}

impl From<UpdateBusinessRequest> for UpdateBusinessCommand {
    fn from(request: UpdateBusinessRequest) -> Self {
        Self {
            name: request.name,
            stage: request.stage,
            area_id: request.area_id,
            fnb_type: request.fnb_type,
            customers: request.customers,
            price_range: request.price_range,
        }
    }
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DeleteBusinessRequest {
    #[serde(default)]
    #[schema(required = true, example = "Kopi Senja")]
    pub confirm_name: String,
}

impl From<DeleteBusinessRequest> for DeleteBusinessCommand {
    fn from(request: DeleteBusinessRequest) -> Self {
        Self {
            confirm_name: request.confirm_name,
        }
    }
}
