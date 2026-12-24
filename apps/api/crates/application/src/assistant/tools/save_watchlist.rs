use std::sync::Arc;

use pandu_domain::approval::{ActionKind, ApprovalAction};
use pandu_domain::area::{Profile, ScoredArea};
use serde_json::{Value, json};

use super::approval_request::failed;
use super::schema::{area_names, business_kind, declaration};
use crate::approval::ApprovalView;
use crate::assistant::approval_gate::ApprovalGate;
use crate::assistant::area_queries::AreaQueries;
use crate::assistant::model::ToolDeclaration;
use crate::assistant::tool::{Tool, ToolAccess, ToolContext, ToolFuture, ToolOutput};
use crate::assistant::tool_args::{profile, required_names, resolve_all};
use crate::assistant::tool_error::ToolError;
use crate::watchlist::profile_label;

const SAVE_LIMIT: usize = 3;
const WAITING: &str = "Belum ada yang disimpan";
const DESCRIPTION: &str = "Meminta persetujuan pemilik untuk menyimpan kecamatan ke daftar incaran. Alat ini TIDAK menyimpan apa pun: hanya membuat permintaan yang harus disetujui pemilik. Tidak ada cara melewati persetujuan.";

fn waiting_for(view: &ApprovalView, area: &ScoredArea, kind: Profile) -> bool {
    let shows = |label: &str, value: &str| {
        view.details
            .iter()
            .any(|detail| detail.label == label && detail.value == value)
    };
    view.kind == ActionKind::SaveWatchlist
        && shows("Area", &area.name)
        && shows("Jenis usaha", profile_label(kind))
}

pub struct SaveWatchlist {
    queries: Arc<dyn AreaQueries>,
    gate: Arc<dyn ApprovalGate>,
}

impl SaveWatchlist {
    #[must_use]
    pub fn new(queries: Arc<dyn AreaQueries>, gate: Arc<dyn ApprovalGate>) -> Self {
        Self { queries, gate }
    }

    async fn ask(&self, context: &ToolContext, args: &Value) -> Result<ToolOutput, ToolError> {
        let owner = context.owner.ok_or(ToolError::NotAllowed)?;
        let kind = profile(args, context)?;
        let wanted = required_names(args, SAVE_LIMIT)?;
        let board = self.queries.board(kind).await?;
        let areas = resolve_all(&wanted, &board)?;
        let pending = self.gate.pending(&owner).await.map_err(failed)?;
        let mut approvals = Vec::new();
        for area in areas {
            if let Some(view) = pending.iter().find(|view| waiting_for(view, area, kind)) {
                approvals.push(view.clone());
                continue;
            }
            let action = ApprovalAction::SaveWatchlist {
                area_id: u32::try_from(area.id).map_err(|_| ToolError::Unavailable)?,
                profile: kind,
            };
            approvals.push(self.gate.request(&owner, action).await.map_err(failed)?);
        }
        let titles: Vec<&str> = approvals.iter().map(|view| view.title.as_str()).collect();
        Ok(ToolOutput {
            data: json!({
                "status": "menunggu_persetujuan",
                "pesan": "Belum ada yang disimpan. Pemilik harus memberi izin.",
                "permintaan": titles,
            }),
            detail: WAITING.to_owned(),
            approvals,
            ..ToolOutput::default()
        })
    }
}

impl Tool for SaveWatchlist {
    fn declaration(&self) -> ToolDeclaration {
        declaration(
            "save_watchlist",
            DESCRIPTION,
            &json!({
                "kecamatan": area_names("Satu sampai tiga nama kecamatan yang ingin disimpan."),
                "jenis_usaha": business_kind(),
            }),
            &["kecamatan"],
        )
    }

    fn access(&self) -> ToolAccess {
        ToolAccess::Owner
    }

    fn title(&self, _args: &Value) -> String {
        "Meminta izinmu".to_owned()
    }

    fn run<'a>(&'a self, context: &'a ToolContext, args: &'a Value) -> ToolFuture<'a> {
        Box::pin(self.ask(context, args))
    }
}
