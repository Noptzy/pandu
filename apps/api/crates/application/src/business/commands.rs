pub struct UpdateBusinessCommand {
    pub name: String,
    pub stage: String,
    pub area_id: Option<i32>,
    pub fnb_type: String,
    pub customers: Vec<String>,
    pub price_range: String,
}

pub struct DeleteBusinessCommand {
    pub confirm_name: String,
}
