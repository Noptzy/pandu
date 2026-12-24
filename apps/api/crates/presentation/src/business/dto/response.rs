use pandu_application::business::BusinessView;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct BusinessResponse {
    pub id: Uuid,
    #[schema(example = "Kopi Senja")]
    pub name: String,
    #[schema(nullable = true, example = "jalan")]
    pub stage: Option<String>,
    #[schema(nullable = true, example = 12)]
    pub area_id: Option<u16>,
    #[schema(nullable = true, example = "kopi")]
    pub fnb_type: Option<String>,
    #[schema(example = json!(["mahasiswa"]))]
    pub customers: Vec<String>,
    #[schema(nullable = true, example = "menengah")]
    pub price_range: Option<String>,
    #[schema(example = true)]
    pub onboarded: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct BusinessEnvelope {
    pub data: BusinessResponse,
}

impl From<&BusinessView> for BusinessResponse {
    fn from(view: &BusinessView) -> Self {
        Self {
            id: view.id,
            name: view.name.clone(),
            stage: view.stage.map(|stage| stage.as_str().to_owned()),
            area_id: view.area_id,
            fnb_type: view.fnb_type.map(|kind| kind.as_str().to_owned()),
            customers: view
                .customers
                .iter()
                .map(|customer| customer.as_str().to_owned())
                .collect(),
            price_range: view.price_range.map(|range| range.as_str().to_owned()),
            onboarded: view.onboarded,
        }
    }
}
