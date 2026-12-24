#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebSettings {
    pub expose_docs: bool,
    pub public_origin: String,
    pub cookie_secure: bool,
}
