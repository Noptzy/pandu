use std::sync::Arc;

use serde_json::{Value, json};

use super::approval_request::{ask_once, nothing_to_ask, waiting};
use super::schema::declaration;
use crate::assistant::approval_gate::ApprovalGate;
use crate::assistant::kitchen_queries::KitchenQueries;
use crate::assistant::model::ToolDeclaration;
use crate::assistant::tool::{Tool, ToolAccess, ToolContext, ToolFuture, ToolOutput};
use crate::assistant::tool_error::ToolError;
use crate::sales::draft_removal;

const NONE_FOUND: &str = "Tidak ada penjualan ganda, jadi tidak ada yang dihapus.";
const DESCRIPTION: &str = "Meminta persetujuan pemilik untuk menghapus baris penjualan yang tercatat ganda. Alat ini TIDAK menghapus apa pun: hanya membuat permintaan yang harus disetujui pemilik.";

pub struct DeleteDuplicateSales {
    kitchen: Arc<dyn KitchenQueries>,
    gate: Arc<dyn ApprovalGate>,
}

impl DeleteDuplicateSales {
    #[must_use]
    pub fn new(kitchen: Arc<dyn KitchenQueries>, gate: Arc<dyn ApprovalGate>) -> Self {
        Self { kitchen, gate }
    }

    async fn ask(&self, context: &ToolContext) -> Result<ToolOutput, ToolError> {
        let owner = context.owner.ok_or(ToolError::NotAllowed)?;
        let ids = self.kitchen.duplicate_ids(&owner).await?;
        let found = ids.len();
        let Ok(action) = draft_removal(ids) else {
            return Ok(nothing_to_ask(NONE_FOUND));
        };
        let wanted = action.clone();
        let view = ask_once(self.gate.as_ref(), &owner, action, |view| {
            view.action == wanted
        })
        .await?;
        let answer = format!(
            "Aku sudah menyiapkan permintaan untuk menghapus **{found} baris penjualan ganda**. Belum ada yang dihapus sampai kamu menekan Hapus."
        );
        Ok(waiting(view, answer))
    }
}

impl Tool for DeleteDuplicateSales {
    fn declaration(&self) -> ToolDeclaration {
        declaration("delete_duplicate_sales", DESCRIPTION, &json!({}), &[])
    }

    fn access(&self) -> ToolAccess {
        ToolAccess::Owner
    }

    fn title(&self, _args: &Value) -> String {
        "Meminta izinmu".to_owned()
    }

    fn run<'a>(&'a self, context: &'a ToolContext, _args: &'a Value) -> ToolFuture<'a> {
        Box::pin(self.ask(context))
    }
}
