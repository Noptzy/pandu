use std::sync::Arc;

use pandu_domain::area::compare::{MAX_COMPARED, MIN_COMPARED};
use serde_json::{Value, json};

use super::schema::{area_names, business_kind, declaration};
use crate::assistant::area_fact::AreaFact;
use crate::assistant::area_queries::AreaQueries;
use crate::assistant::events::{MapEffect, MapMode};
use crate::assistant::model::ToolDeclaration;
use crate::assistant::tool::{Tool, ToolAccess, ToolContext, ToolFuture, ToolOutput};
use crate::assistant::tool_args::{profile, required_names, resolve_all};
use crate::assistant::tool_error::ToolError;
use crate::watchlist::profile_code;

const DESCRIPTION: &str = "Membandingkan 2 sampai 3 kecamatan pada enam faktor, menentukan yang unggul, dan menandainya A, B, C di peta.";

fn by_rank(facts: &[AreaFact]) -> Vec<&AreaFact> {
    let mut ranked: Vec<&AreaFact> = facts.iter().collect();
    ranked.sort_by_key(|fact| fact.rank);
    ranked
}

pub struct CompareAreas {
    queries: Arc<dyn AreaQueries>,
}

impl CompareAreas {
    #[must_use]
    pub fn new(queries: Arc<dyn AreaQueries>) -> Self {
        Self { queries }
    }

    async fn compare(&self, context: &ToolContext, args: &Value) -> Result<ToolOutput, ToolError> {
        let kind = profile(args, context)?;
        let wanted = required_names(args, MAX_COMPARED)?;
        let board = self.queries.board(kind).await?;
        let ids: Vec<i16> = resolve_all(&wanted, &board)?
            .iter()
            .map(|area| area.id)
            .collect();
        if ids.len() < MIN_COMPARED {
            return Err(ToolError::invalid(
                "Perbandingan butuh 2 sampai 3 kecamatan yang berbeda.",
            ));
        }
        let result = self.queries.compare(&ids, kind).await?;
        let facts: Vec<AreaFact> = result.areas.iter().map(AreaFact::from_detail).collect();
        let ranked = by_rank(&facts);
        let detail = ranked.first().map_or_else(String::new, |best| {
            format!("Tertinggi {}, {}", best.name, best.score)
        });
        let compare = ranked.iter().map(|fact| fact.id).collect();
        Ok(ToolOutput {
            data: json!({
                "jenis_usaha": profile_code(kind),
                "pemenang": result.comparison.winner_name,
                "ringkasan": result.comparison.summary,
                "kecamatan": facts.iter().map(AreaFact::to_json).collect::<Vec<_>>(),
            }),
            detail,
            map: Some(MapEffect {
                mode: Some(MapMode::for_profile(kind)),
                select: None,
                compare,
            }),
            areas: facts,
            ..ToolOutput::default()
        })
    }
}

impl Tool for CompareAreas {
    fn declaration(&self) -> ToolDeclaration {
        declaration(
            "compare_areas",
            DESCRIPTION,
            &json!({
                "kecamatan": area_names("Dua sampai tiga nama kecamatan."),
                "jenis_usaha": business_kind(),
            }),
            &["kecamatan"],
        )
    }

    fn access(&self) -> ToolAccess {
        ToolAccess::Anyone
    }

    fn title(&self, _args: &Value) -> String {
        "Membandingkan hasilnya".to_owned()
    }

    fn run<'a>(&'a self, context: &'a ToolContext, args: &'a Value) -> ToolFuture<'a> {
        Box::pin(self.compare(context, args))
    }
}
