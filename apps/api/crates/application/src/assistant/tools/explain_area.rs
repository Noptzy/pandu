use std::sync::Arc;

use serde_json::{Value, json};

use super::schema::{business_kind, declaration};
use crate::assistant::area_fact::AreaFact;
use crate::assistant::area_queries::AreaQueries;
use crate::assistant::events::{MapEffect, MapMode};
use crate::assistant::model::ToolDeclaration;
use crate::assistant::tool::{Tool, ToolAccess, ToolContext, ToolFuture, ToolOutput};
use crate::assistant::tool_args::{first_name, profile, required_names, resolve_all};
use crate::assistant::tool_error::ToolError;
use crate::watchlist::profile_code;

const DESCRIPTION: &str = "Menjelaskan skor satu kecamatan: peringkat, enam faktor, alasan, risiko, jumlah usaha, dan perkiraan calon pelanggan.";

pub struct ExplainArea {
    queries: Arc<dyn AreaQueries>,
}

impl ExplainArea {
    #[must_use]
    pub fn new(queries: Arc<dyn AreaQueries>) -> Self {
        Self { queries }
    }

    async fn explain(&self, context: &ToolContext, args: &Value) -> Result<ToolOutput, ToolError> {
        let kind = profile(args, context)?;
        let wanted = required_names(args, 1)?;
        let board = self.queries.board(kind).await?;
        let id = resolve_all(&wanted, &board)?
            .first()
            .map(|area| area.id)
            .ok_or_else(|| ToolError::invalid("Sebutkan nama kecamatannya."))?;
        let detail = self.queries.detail(id, kind).await?;
        let fact = AreaFact::from_detail(&detail);
        let mut data = fact.to_json();
        data["jenis_usaha"] = json!(profile_code(kind));
        data["alasan"] = json!(detail.reasons);
        data["risiko"] = json!(detail.risks);
        data["keyakinan_data"] = json!(detail.confidence);
        Ok(ToolOutput {
            data,
            detail: format!("{} dari 100, peringkat {} dari 30", fact.score, fact.rank),
            map: Some(MapEffect {
                mode: Some(MapMode::for_profile(kind)),
                select: Some(id),
                compare: Vec::new(),
            }),
            areas: vec![fact],
            ..ToolOutput::default()
        })
    }
}

impl Tool for ExplainArea {
    fn declaration(&self) -> ToolDeclaration {
        declaration(
            "explain_area",
            DESCRIPTION,
            &json!({
                "kecamatan": { "type": "string", "description": "Satu nama kecamatan." },
                "jenis_usaha": business_kind(),
            }),
            &["kecamatan"],
        )
    }

    fn access(&self) -> ToolAccess {
        ToolAccess::Anyone
    }

    fn title(&self, args: &Value) -> String {
        first_name(args).map_or_else(
            || "Mengambil skor kecamatan".to_owned(),
            |name| format!("Mengambil skor {name}"),
        )
    }

    fn run<'a>(&'a self, context: &'a ToolContext, args: &'a Value) -> ToolFuture<'a> {
        Box::pin(self.explain(context, args))
    }
}
