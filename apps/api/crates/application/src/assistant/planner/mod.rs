mod compare_flow;
mod explain_flow;
mod fewest_flow;
mod kitchen_flow;
mod overview_flow;
mod save_flow;

use pandu_domain::area::Profile;
use pandu_domain::conversation::PastTurn;

use super::area_queries::AreaQueries;
use super::intent::{Intent, asks_to_save, read_intent, stated_profile};
use super::phrases::{ACCOUNT_NEEDED, UNKNOWN_REQUEST, UNKNOWN_VISITOR_REQUEST, WHICH_AREA};
use super::runner::StepRunner;
use super::tool_error::ToolError;

#[derive(Debug, Clone, Copy)]
pub struct LocalRequest<'a> {
    pub message: &'a str,
    pub history: &'a [PastTurn],
    pub profile: Option<Profile>,
}

pub async fn run_local(
    queries: &dyn AreaQueries,
    runner: &mut StepRunner<'_>,
    request: LocalRequest<'_>,
) -> Result<String, ToolError> {
    let stated = stated_profile(request.message).or(request.profile);
    let profile = stated.unwrap_or(Profile::Coffee);
    let board = queries.board(profile).await?;
    let wants_save = asks_to_save(request.message);
    match read_intent(request.message, request.history, &board) {
        Intent::Compare(names) => compare_flow::run(runner, &names, profile).await,
        Intent::Overview => overview_flow::run(runner, profile).await,
        Intent::Fewest => {
            fewest_flow::run(runner, stated.unwrap_or(Profile::Eatery), wants_save).await
        }
        Intent::Explain(name) => {
            let name = name
                .or_else(|| {
                    board
                        .iter()
                        .min_by_key(|area| area.rank)
                        .map(|area| area.name.clone())
                })
                .ok_or(ToolError::Unavailable)?;
            explain_flow::run(runner, &name, profile, wants_save).await
        }
        Intent::Save(names) => save_flow::run(runner, &names, profile).await,
        Intent::Kitchen(wanted) => kitchen_flow::run(runner, wanted, request.message).await,
        Intent::Unknown => Ok(match (wants_save, runner.is_owner()) {
            (false, true) => UNKNOWN_REQUEST,
            (false, false) => UNKNOWN_VISITOR_REQUEST,
            (true, true) => WHICH_AREA,
            (true, false) => ACCOUNT_NEEDED,
        }
        .to_owned()),
    }
}
