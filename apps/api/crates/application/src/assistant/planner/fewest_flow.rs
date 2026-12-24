use pandu_domain::area::Profile;
use serde_json::json;

use crate::assistant::events::{MapEffect, MapMode};
use crate::assistant::phrases::{fewest_rivals, listed};
use crate::assistant::runner::StepRunner;
use crate::assistant::tool_error::ToolError;
use crate::watchlist::profile_code;

const SHOWN: usize = 3;
const TITLES: [&str; 2] = [
    "Menghitung pesaing per 1.000 calon pelanggan",
    "Mengurutkan dari yang paling sedikit",
];
const READ: &str = "30 kecamatan";

pub async fn run(
    runner: &mut StepRunner<'_>,
    profile: Profile,
    wants_save: bool,
) -> Result<String, ToolError> {
    let args = json!({
        "urut": "pesaing_sedikit",
        "jumlah": SHOWN,
        "jenis_usaha": profile_code(profile),
    });
    let save = wants_save && runner.is_owner();
    let mut titles = TITLES.map(str::to_owned).to_vec();
    if save {
        titles.push(runner.title("save_watchlist", &args));
    }
    let first = runner.declare(titles).await;
    let found = runner.call(first, "find_areas", &args, Some(READ)).await?;
    let names: Vec<&str> = found.areas.iter().map(|area| area.name.as_str()).collect();
    let mut by_score: Vec<_> = found.areas.iter().collect();
    by_score.sort_by_key(|area| area.rank);
    let marks = MapEffect {
        mode: Some(MapMode::for_profile(profile)),
        select: None,
        compare: by_score.iter().map(|area| area.id).collect(),
    };
    runner.note(first + 1, listed(&names), Some(marks)).await;
    if save {
        let wanted = json!({ "kecamatan": names, "jenis_usaha": profile_code(profile) });
        runner
            .call(first + 2, "save_watchlist", &wanted, None)
            .await?;
    }
    Ok(fewest_rivals(&names, profile))
}
