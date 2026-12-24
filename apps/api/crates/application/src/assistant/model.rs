use serde_json::Value;
use thiserror::Error;

#[derive(Debug, Clone, PartialEq)]
pub struct ToolDeclaration {
    pub name: String,
    pub description: String,
    pub parameters: Value,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ToolCall {
    pub id: Option<String>,
    pub name: String,
    pub args: Value,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ToolResult {
    pub id: Option<String>,
    pub name: String,
    pub response: Value,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ModelMessage {
    User(String),
    Assistant(String),
    Calls(Value),
    Results(Vec<ToolResult>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct ModelRequest {
    pub instruction: String,
    pub messages: Vec<ModelMessage>,
    pub tools: Vec<ToolDeclaration>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ModelReply {
    pub text: Option<String>,
    pub calls: Vec<ToolCall>,
    pub content: Value,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum ModelError {
    #[error("kunci model belum diisi")]
    NotConfigured,
    #[error("layanan model tidak bisa dijangkau")]
    Unavailable,
    #[error("layanan model tidak menjawab tepat waktu")]
    TimedOut,
    #[error("layanan model menolak permintaan")]
    Rejected,
    #[error("jawaban model tidak terbaca")]
    Malformed,
}

pub trait ModelClient: Send + Sync {
    fn is_configured(&self) -> bool;

    fn generate(
        &self,
        request: &ModelRequest,
    ) -> impl Future<Output = Result<ModelReply, ModelError>> + Send;
}
