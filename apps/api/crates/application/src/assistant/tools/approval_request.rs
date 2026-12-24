use pandu_domain::approval::{ActionKind, ApprovalAction};
use serde_json::json;

use crate::approval::{ApprovalError, ApprovalView};
use crate::assistant::approval_gate::ApprovalGate;
use crate::assistant::tool::ToolOutput;
use crate::assistant::tool_error::ToolError;
use crate::auth::owner::AuthenticatedOwner;

pub const WAITING_DETAIL: &str = "Belum ada yang diubah";

#[must_use]
pub fn failed(error: ApprovalError) -> ToolError {
    match error {
        ApprovalError::Infrastructure(storage) => storage.into(),
        _ => ToolError::invalid("Permintaan persetujuan belum bisa dibuat."),
    }
}

pub async fn ask_once(
    gate: &dyn ApprovalGate,
    owner: &AuthenticatedOwner,
    action: ApprovalAction,
    same: impl Fn(&ApprovalView) -> bool,
) -> Result<ApprovalView, ToolError> {
    let kind: ActionKind = action.kind();
    let pending = gate.pending(owner).await.map_err(failed)?;
    if let Some(view) = pending
        .into_iter()
        .find(|view| view.kind == kind && same(view))
    {
        return Ok(view);
    }
    gate.request(owner, action).await.map_err(failed)
}

#[must_use]
pub fn waiting(view: ApprovalView, answer: String) -> ToolOutput {
    ToolOutput {
        data: json!({
            "status": "menunggu_persetujuan",
            "pesan": "Belum ada yang diubah. Pemilik harus memberi izin.",
            "permintaan": view.title,
        }),
        detail: WAITING_DETAIL.to_owned(),
        answer,
        approvals: vec![view],
        ..ToolOutput::default()
    }
}

#[must_use]
pub fn nothing_to_ask(reason: &str) -> ToolOutput {
    ToolOutput {
        data: json!({ "status": "tidak_ada_permintaan", "pesan": reason }),
        detail: reason.to_owned(),
        answer: reason.to_owned(),
        ..ToolOutput::default()
    }
}
