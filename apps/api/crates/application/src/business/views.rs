use pandu_domain::business::{Business, BusinessStage, CustomerSegment, FnbType, PriceRange};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BusinessView {
    pub id: Uuid,
    pub name: String,
    pub stage: Option<BusinessStage>,
    pub area_id: Option<u16>,
    pub fnb_type: Option<FnbType>,
    pub customers: Vec<CustomerSegment>,
    pub price_range: Option<PriceRange>,
    pub onboarded: bool,
}

impl BusinessView {
    #[must_use]
    pub fn new(business: &Business) -> Self {
        let profile = business.profile();
        Self {
            id: business.id(),
            name: business.name().as_str().to_owned(),
            stage: profile.stage,
            area_id: profile.current_area,
            fnb_type: profile.fnb_type,
            customers: profile.customers.iter().flatten().copied().collect(),
            price_range: profile.price_range,
            onboarded: business.has_completed_welcome(),
        }
    }
}
