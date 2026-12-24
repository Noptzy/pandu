use serde_json::{Value, json};

use crate::assistant::kitchen_intent::KitchenIntent;
use crate::assistant::kitchen_phrases::PRODUCTION_ACCOUNT_NEEDED;
use crate::assistant::runner::StepRunner;
use crate::assistant::tool::ToolOutput;
use crate::assistant::tool_error::ToolError;

const fn steps(wanted: KitchenIntent) -> &'static [&'static str] {
    match wanted {
        KitchenIntent::Plan => &[
            "read_sales",
            "compute_production_priority",
            "check_stock",
            "save_production_plan",
        ],
        KitchenIntent::Duplicates => &["read_sales", "delete_duplicate_sales"],
        KitchenIntent::Reason | KitchenIntent::Stock => &["check_stock"],
        KitchenIntent::Sales => &["read_sales"],
    }
}

fn answer(wanted: KitchenIntent, outputs: &[ToolOutput]) -> String {
    let said = |index: usize| {
        outputs
            .get(index)
            .map_or("", |output| output.answer.as_str())
    };
    match wanted {
        KitchenIntent::Plan | KitchenIntent::Duplicates => said(1).to_owned(),
        KitchenIntent::Reason | KitchenIntent::Stock | KitchenIntent::Sales => said(0).to_owned(),
    }
}

pub async fn run(
    runner: &mut StepRunner<'_>,
    wanted: KitchenIntent,
    message: &str,
) -> Result<String, ToolError> {
    if !runner.is_owner() {
        return Ok(PRODUCTION_ACCOUNT_NEEDED.to_owned());
    }
    let args: Value = match wanted {
        KitchenIntent::Reason => json!({ "menu": message }),
        _ => json!({}),
    };
    let tools = steps(wanted);
    let titles = tools.iter().map(|tool| runner.title(tool, &args)).collect();
    let first = runner.declare(titles).await;
    let mut outputs = Vec::with_capacity(tools.len());
    for (offset, tool) in tools.iter().enumerate() {
        outputs.push(runner.call(first + offset, tool, &args, None).await?);
    }
    Ok(answer(wanted, &outputs))
}
