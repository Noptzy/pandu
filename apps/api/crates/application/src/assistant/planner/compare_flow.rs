use pandu_domain::area::Profile;
use serde_json::{Value, json};

use crate::assistant::phrases::comparison;
use crate::assistant::runner::StepRunner;
use crate::assistant::tool_error::ToolError;
use crate::watchlist::profile_code;

const READING_STEPS: [&str; 3] = ["find_areas", "score_areas", "compare_areas"];

pub async fn run(
    runner: &mut StepRunner<'_>,
    names: &[String],
    profile: Profile,
) -> Result<String, ToolError> {
    let args = json!({ "kecamatan": names, "jenis_usaha": profile_code(profile) });
    let mut titles: Vec<String> = READING_STEPS
        .iter()
        .map(|tool| runner.title(tool, &args))
        .collect();
    if runner.is_owner() {
        titles.push(runner.title("save_watchlist", &args));
    }
    let first = runner.declare(titles).await;
    runner.call(first, "find_areas", &args, None).await?;
    runner.call(first + 1, "score_areas", &args, None).await?;
    let compared = runner.call(first + 2, "compare_areas", &args, None).await?;
    let winner = compared.data.get("pemenang").and_then(Value::as_str);
    let best = compared
        .areas
        .iter()
        .find(|area| Some(area.name.as_str()) == winner)
        .ok_or(ToolError::Unavailable)?;
    if runner.is_owner() {
        let save = json!({ "kecamatan": [best.name], "jenis_usaha": profile_code(profile) });
        runner
            .call(first + 3, "save_watchlist", &save, None)
            .await?;
    }
    Ok(comparison(best, compared.areas.len(), profile))
}
