use pandu_domain::area::Profile;
use serde_json::json;

use crate::assistant::phrases::{business, listed, overview};
use crate::assistant::runner::StepRunner;
use crate::assistant::tool_error::ToolError;
use crate::watchlist::profile_code;

const TOP: usize = 5;
const MARK: &str = "Menandai lima teratas";
const READ: &str = "30 kecamatan";

pub async fn run(runner: &mut StepRunner<'_>, profile: Profile) -> Result<String, ToolError> {
    let args = json!({ "urut": "skor", "jumlah": TOP, "jenis_usaha": profile_code(profile) });
    let reading = format!("Mengambil skor {}", business(profile));
    let first = runner.declare(vec![reading, MARK.to_owned()]).await;
    let found = runner.call(first, "find_areas", &args, Some(READ)).await?;
    let names: Vec<&str> = found.areas.iter().map(|area| area.name.as_str()).collect();
    runner.note(first + 1, listed(&names), None).await;
    Ok(overview(&names, profile))
}
