use serde_json::json;

use super::grounding::is_grounded;
use super::model::{ModelClient, ModelError, ModelMessage, ModelRequest, ToolCall, ToolResult};
use super::runner::StepRunner;

pub const MAX_MODEL_CALLS: usize = 6;
pub const MAX_TOOL_CALLS: usize = 8;
const ANSWER_MAX_CHARS: usize = 4_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoopOutcome {
    Answered(String),
    StepLimit,
    Ungrounded,
    Failed(ModelError),
}

fn final_answer(text: Option<String>) -> LoopOutcome {
    let answer: String = text
        .unwrap_or_default()
        .trim()
        .chars()
        .take(ANSWER_MAX_CHARS)
        .collect();
    if answer.is_empty() {
        LoopOutcome::Failed(ModelError::Malformed)
    } else {
        LoopOutcome::Answered(answer)
    }
}

async fn run_calls(runner: &mut StepRunner<'_>, calls: &[ToolCall]) -> Vec<ToolResult> {
    let titles = calls
        .iter()
        .map(|call| runner.title(&call.name, &call.args))
        .collect();
    let first = runner.declare(titles).await;
    let mut results = Vec::with_capacity(calls.len());
    for (offset, call) in calls.iter().enumerate() {
        let response = match runner
            .call(first + offset, &call.name, &call.args, None)
            .await
        {
            Ok(output) => json!({ "result": output.data }),
            Err(error) => json!({ "error": error.to_string() }),
        };
        results.push(ToolResult {
            id: call.id.clone(),
            name: call.name.clone(),
            response,
        });
    }
    results
}

pub async fn run_model<M: ModelClient>(
    model: &M,
    runner: &mut StepRunner<'_>,
    instruction: String,
    messages: Vec<ModelMessage>,
) -> LoopOutcome {
    let mut request = ModelRequest {
        instruction,
        messages,
        tools: runner.declarations(),
    };
    let mut used = 0;
    for _ in 0..MAX_MODEL_CALLS {
        let reply = match model.generate(&request).await {
            Ok(reply) => reply,
            Err(error) => return LoopOutcome::Failed(error),
        };
        if reply.calls.is_empty() {
            return match final_answer(reply.text) {
                LoopOutcome::Answered(text) if !is_grounded(&text, &request) => {
                    LoopOutcome::Ungrounded
                }
                outcome => outcome,
            };
        }
        used += reply.calls.len();
        if used > MAX_TOOL_CALLS {
            return LoopOutcome::StepLimit;
        }
        let results = run_calls(runner, &reply.calls).await;
        request.messages.push(ModelMessage::Calls(reply.content));
        request.messages.push(ModelMessage::Results(results));
    }
    LoopOutcome::StepLimit
}
