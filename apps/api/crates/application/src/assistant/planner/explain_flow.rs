use pandu_domain::area::Profile;
use serde_json::json;

use crate::assistant::phrases::{explanation, strongest};
use crate::assistant::runner::StepRunner;
use crate::assistant::tool_error::ToolError;
use crate::watchlist::profile_code;

const COMPARED_WITH_OTHERS: &str = "Membandingkan dengan 29 kecamatan lain";

pub async fn run(
    runner: &mut StepRunner<'_>,
    name: &str,
    profile: Profile,
    wants_save: bool,
) -> Result<String, ToolError> {
    let args = json!({ "kecamatan": name, "jenis_usaha": profile_code(profile) });
    let save = wants_save && runner.is_owner();
    let mut titles = vec![
        runner.title("explain_area", &args),
        COMPARED_WITH_OTHERS.to_owned(),
    ];
    if save {
        titles.push(runner.title("save_watchlist", &args));
    }
    let first = runner.declare(titles).await;
    let explained = runner.call(first, "explain_area", &args, None).await?;
    let area = explained.areas.first().ok_or(ToolError::Unavailable)?;
    runner.note(first + 1, strongest(area), None).await;
    if save {
        runner
            .call(first + 2, "save_watchlist", &args, None)
            .await?;
    }
    Ok(explanation(area, profile))
}
