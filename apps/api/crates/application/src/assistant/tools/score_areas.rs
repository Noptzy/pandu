use std::sync::Arc;

use pandu_domain::area::{AreaScore, ProfileWeights, ScoredArea, Verdict, rank_areas};
use serde_json::{Map, Value, json};

use super::schema::{area_names, business_kind, declaration};
use crate::assistant::area_fact::AreaFact;
use crate::assistant::area_queries::AreaQueries;
use crate::assistant::events::{MapEffect, MapMode};
use crate::assistant::model::ToolDeclaration;
use crate::assistant::phrases::business;
use crate::assistant::tool::{Tool, ToolAccess, ToolContext, ToolFuture, ToolOutput};
use crate::assistant::tool_args::{PROFILE_KEY, profile, required_names, resolve_all};
use crate::assistant::tool_error::ToolError;
use crate::assistant::weights::{WEIGHT_NAMES, normalise};
use crate::watchlist::{parse_profile_code, profile_code};

const NAMED_LIMIT: usize = 10;
const DEFAULT_WEIGHTS: &str = "6 faktor, bobot bawaan";
const OWN_WEIGHTS: &str = "6 faktor, bobot pilihanmu";
const DESCRIPTION: &str = "Menghitung skor kelayakan (0 sampai 100) dan peringkat kecamatan yang disebut. Boleh memakai bobot sendiri bila pengguna mementingkan faktor tertentu; tanpa bobot dipakai bobot bawaan PANDU.";

fn weights(args: &Value) -> Result<Option<ProfileWeights>, ToolError> {
    match args.get("bobot") {
        None | Some(Value::Null) => Ok(None),
        Some(given) => normalise(given).map(Some),
    }
}

fn reweighted(board: &[ScoredArea], weights: &ProfileWeights) -> Result<Vec<AreaFact>, ToolError> {
    let scores: Vec<AreaScore> = board
        .iter()
        .map(|area| AreaScore::compute(&area.facts.factors, weights))
        .collect();
    let ranks = rank_areas(&scores).map_err(|_| ToolError::Unavailable)?;
    Ok(board
        .iter()
        .zip(scores)
        .zip(ranks)
        .map(|((area, score), rank)| AreaFact {
            score: score.rounded(),
            rank: rank.get(),
            verdict: Verdict::from_score(score),
            ..AreaFact::of(area)
        })
        .collect())
}

fn shown_weights(weights: &ProfileWeights) -> Value {
    let shares: Map<String, Value> = WEIGHT_NAMES
        .iter()
        .map(|(name, key)| ((*name).to_owned(), json!(weights.get(*key))))
        .collect();
    Value::Object(shares)
}

pub struct ScoreAreas {
    queries: Arc<dyn AreaQueries>,
}

impl ScoreAreas {
    #[must_use]
    pub fn new(queries: Arc<dyn AreaQueries>) -> Self {
        Self { queries }
    }

    async fn score(&self, context: &ToolContext, args: &Value) -> Result<ToolOutput, ToolError> {
        let kind = profile(args, context)?;
        let wanted = required_names(args, NAMED_LIMIT)?;
        let custom = weights(args)?;
        let board = self.queries.board(kind).await?;
        let chosen = resolve_all(&wanted, &board)?;
        let all = match &custom {
            Some(weights) => reweighted(&board, weights)?,
            None => board.iter().map(AreaFact::of).collect(),
        };
        let facts: Vec<AreaFact> = chosen
            .iter()
            .filter_map(|area| all.iter().find(|fact| fact.id == area.id).cloned())
            .collect();
        let detail = if custom.is_some() {
            OWN_WEIGHTS
        } else {
            DEFAULT_WEIGHTS
        };
        let mut data = json!({
            "jenis_usaha": profile_code(kind),
            "kecamatan": facts.iter().map(AreaFact::to_json).collect::<Vec<_>>(),
        });
        if let Some(weights) = &custom {
            data["bobot_total_100"] = shown_weights(weights);
        }
        Ok(ToolOutput {
            data,
            detail: detail.to_owned(),
            map: Some(MapEffect {
                mode: Some(MapMode::for_profile(kind)),
                ..MapEffect::default()
            }),
            areas: facts,
            ..ToolOutput::default()
        })
    }
}

impl Tool for ScoreAreas {
    fn declaration(&self) -> ToolDeclaration {
        let weight_fields: Map<String, Value> = WEIGHT_NAMES
            .iter()
            .map(|(name, _)| ((*name).to_owned(), json!({ "type": "number" })))
            .collect();
        declaration(
            "score_areas",
            DESCRIPTION,
            &json!({
                "kecamatan": area_names("Nama kecamatan yang dinilai."),
                "jenis_usaha": business_kind(),
                "bobot": {
                    "type": "object",
                    "description": "Opsional. Porsi tiap faktor, boleh persen atau pecahan.",
                    "properties": weight_fields,
                },
            }),
            &["kecamatan"],
        )
    }

    fn access(&self) -> ToolAccess {
        ToolAccess::Anyone
    }

    fn title(&self, args: &Value) -> String {
        args.get(PROFILE_KEY)
            .and_then(Value::as_str)
            .and_then(parse_profile_code)
            .map_or_else(
                || "Menghitung skor".to_owned(),
                |kind| format!("Menghitung skor {}", business(kind)),
            )
    }

    fn run<'a>(&'a self, context: &'a ToolContext, args: &'a Value) -> ToolFuture<'a> {
        Box::pin(self.score(context, args))
    }
}
