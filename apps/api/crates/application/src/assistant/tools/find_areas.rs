use std::cmp::Reverse;
use std::sync::Arc;

use pandu_domain::area::{FactorKey, FactorReading, Profile, ScoredArea};
use serde_json::{Value, json};

use super::schema::{area_names, business_kind, declaration};
use crate::assistant::area_fact::AreaFact;
use crate::assistant::area_queries::AreaQueries;
use crate::assistant::events::{MapEffect, MapMode};
use crate::assistant::model::ToolDeclaration;
use crate::assistant::phrases::listed;
use crate::assistant::tool::{Tool, ToolAccess, ToolContext, ToolFuture, ToolOutput};
use crate::assistant::tool_args::{count, names, profile, resolve_all};
use crate::assistant::tool_error::ToolError;
use crate::watchlist::profile_code;

const NAMED_LIMIT: usize = 10;
const DEFAULT_COUNT: usize = 3;
const DESCRIPTION: &str = "Mencari kecamatan di Kota Bandung. Pakai untuk memastikan nama kecamatan, atau untuk mengurutkan 30 kecamatan dari skor tertinggi, pesaing paling sedikit, atau usaha F&B paling padat.";

#[derive(Clone, Copy)]
enum Order {
    Score,
    FewestCompetitors,
    Densest,
}

fn order(args: &Value) -> Result<Order, ToolError> {
    match args.get("urut").and_then(Value::as_str) {
        None | Some("skor") => Ok(Order::Score),
        Some("pesaing_sedikit") => Ok(Order::FewestCompetitors),
        Some("kepadatan") => Ok(Order::Densest),
        Some(_) => Err(ToolError::invalid(
            "Urutan harus skor, pesaing_sedikit, atau kepadatan.",
        )),
    }
}

fn sorted(board: &[ScoredArea], order: Order) -> Vec<&ScoredArea> {
    let mut areas: Vec<&ScoredArea> = board.iter().collect();
    match order {
        Order::Score => areas.sort_by_key(|area| area.rank),
        Order::Densest => areas.sort_by_key(|area| area.density_rank),
        Order::FewestCompetitors => areas.sort_by_key(|area| {
            let room = FactorReading::of(&area.facts.factors, FactorKey::Competition).value;
            Reverse((room, area.score))
        }),
    }
    areas
}

fn output(areas: &[&ScoredArea], kind: Profile, detail: String) -> ToolOutput {
    let facts: Vec<AreaFact> = areas.iter().map(|area| AreaFact::of(area)).collect();
    let entries: Vec<Value> = areas
        .iter()
        .zip(&facts)
        .map(|(area, fact)| {
            let mut entry = fact.to_json();
            entry["usaha_fnb_per_km2"] = json!(area.density_per_km2);
            entry
        })
        .collect();
    ToolOutput {
        data: json!({ "jenis_usaha": profile_code(kind), "kecamatan": entries }),
        areas: facts,
        detail,
        ..ToolOutput::default()
    }
}

pub struct FindAreas {
    queries: Arc<dyn AreaQueries>,
}

impl FindAreas {
    #[must_use]
    pub fn new(queries: Arc<dyn AreaQueries>) -> Self {
        Self { queries }
    }

    async fn find(&self, context: &ToolContext, args: &Value) -> Result<ToolOutput, ToolError> {
        let kind = profile(args, context)?;
        let wanted = names(args, NAMED_LIMIT)?;
        let sorting = order(args)?;
        let board = self.queries.board(kind).await?;
        if !wanted.is_empty() {
            let areas = resolve_all(&wanted, &board)?;
            let detail = format!("{} kecamatan ditemukan", areas.len());
            return Ok(output(&areas, kind, detail));
        }
        let mut areas = sorted(&board, sorting);
        areas.truncate(count(args, DEFAULT_COUNT, NAMED_LIMIT));
        let found: Vec<&str> = areas.iter().map(|area| area.name.as_str()).collect();
        let mode = match sorting {
            Order::Densest => MapMode::Density,
            Order::Score | Order::FewestCompetitors => MapMode::for_profile(kind),
        };
        Ok(ToolOutput {
            map: Some(MapEffect {
                mode: Some(mode),
                ..MapEffect::default()
            }),
            ..output(&areas, kind, found.join(", "))
        })
    }
}

impl Tool for FindAreas {
    fn declaration(&self) -> ToolDeclaration {
        declaration(
            "find_areas",
            DESCRIPTION,
            &json!({
                "kecamatan": area_names("Nama kecamatan yang dicari. Kosongkan untuk mencari dari semua kecamatan."),
                "jenis_usaha": business_kind(),
                "urut": { "type": "string", "enum": ["skor", "pesaing_sedikit", "kepadatan"] },
                "jumlah": { "type": "integer", "description": "Berapa kecamatan yang dikembalikan, 1 sampai 10." },
            }),
            &[],
        )
    }

    fn access(&self) -> ToolAccess {
        ToolAccess::Anyone
    }

    fn title(&self, args: &Value) -> String {
        let wanted = names(args, NAMED_LIMIT).unwrap_or_default();
        if wanted.is_empty() {
            return "Mencari wilayah".to_owned();
        }
        let shown: Vec<&str> = wanted.iter().map(String::as_str).collect();
        format!("Mencari {}", listed(&shown))
    }

    fn run<'a>(&'a self, context: &'a ToolContext, args: &'a Value) -> ToolFuture<'a> {
        Box::pin(self.find(context, args))
    }
}
