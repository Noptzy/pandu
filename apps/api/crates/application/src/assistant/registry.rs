use std::sync::Arc;

use serde_json::Value;

use super::model::ToolDeclaration;
use super::tool::{Tool, ToolAccess, ToolContext, ToolOutput};
use super::tool_error::ToolError;

const UNTITLED_STEP: &str = "Menjalankan langkah";

#[derive(Clone, Default)]
pub struct ToolRegistry {
    tools: Vec<(String, Arc<dyn Tool>)>,
}

fn allowed(access: ToolAccess, context: &ToolContext) -> bool {
    match access {
        ToolAccess::Anyone => true,
        ToolAccess::Owner => context.owner.is_some(),
    }
}

impl ToolRegistry {
    #[must_use]
    pub fn with(mut self, tool: impl Tool + 'static) -> Self {
        self.tools.push((tool.declaration().name, Arc::new(tool)));
        self
    }

    fn find(&self, name: &str) -> Option<&Arc<dyn Tool>> {
        self.tools
            .iter()
            .find(|(known, _)| known == name)
            .map(|(_, tool)| tool)
    }

    #[must_use]
    pub fn declarations(&self, context: &ToolContext) -> Vec<ToolDeclaration> {
        self.tools
            .iter()
            .filter(|(_, tool)| allowed(tool.access(), context))
            .map(|(_, tool)| tool.declaration())
            .collect()
    }

    #[must_use]
    pub fn title(&self, name: &str, args: &Value) -> String {
        self.find(name)
            .map_or_else(|| UNTITLED_STEP.to_owned(), |tool| tool.title(args))
    }

    pub async fn run(
        &self,
        name: &str,
        context: &ToolContext,
        args: &Value,
    ) -> Result<ToolOutput, ToolError> {
        let tool = self.find(name).ok_or(ToolError::UnknownTool)?;
        if !allowed(tool.access(), context) {
            return Err(ToolError::NotAllowed);
        }
        tool.run(context, args).await
    }
}
