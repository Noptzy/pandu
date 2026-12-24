use pandu_domain::area::Profile;
use serde_json::json;

use crate::assistant::phrases::{ACCOUNT_NEEDED, save_requested};
use crate::assistant::runner::StepRunner;
use crate::assistant::tool_error::ToolError;
use crate::watchlist::profile_code;

pub async fn run(
    runner: &mut StepRunner<'_>,
    names: &[String],
    profile: Profile,
) -> Result<String, ToolError> {
    if !runner.is_owner() {
        return Ok(ACCOUNT_NEEDED.to_owned());
    }
    let args = json!({ "kecamatan": names, "jenis_usaha": profile_code(profile) });
    let title = runner.title("save_watchlist", &args);
    let first = runner.declare(vec![title]).await;
    runner.call(first, "save_watchlist", &args, None).await?;
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    Ok(save_requested(&names))
}
