use std::pin::Pin;

use pandu_domain::area::Profile;
use pandu_domain::conversation::PlanRow;
use serde_json::Value;

use super::area_fact::AreaFact;
use super::events::MapEffect;
use super::model::ToolDeclaration;
use super::tool_error::ToolError;
use crate::approval::ApprovalView;
use crate::auth::owner::AuthenticatedOwner;

pub type ToolFuture<'a> = Pin<Box<dyn Future<Output = Result<ToolOutput, ToolError>> + Send + 'a>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolAccess {
    Anyone,
    Owner,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ToolContext {
    pub owner: Option<AuthenticatedOwner>,
    pub profile: Profile,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ToolOutput {
    pub data: Value,
    pub areas: Vec<AreaFact>,
    pub detail: String,
    pub map: Option<MapEffect>,
    pub production: Vec<PlanRow>,
    pub answer: String,
    pub approvals: Vec<ApprovalView>,
}

pub trait Tool: Send + Sync {
    fn declaration(&self) -> ToolDeclaration;

    fn access(&self) -> ToolAccess;

    fn title(&self, args: &Value) -> String;

    fn run<'a>(&'a self, context: &'a ToolContext, args: &'a Value) -> ToolFuture<'a>;
}
