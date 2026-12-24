use std::future::ready;

use pandu_domain::approval::{ActionSummary, Actor, ApprovalAction, Detail};
use uuid::Uuid;

use super::action_executor::{ActionExecutor, ActionFailure};

#[derive(Debug, Clone, Copy, Default)]
pub struct NotYetAvailable;

fn summary(title: impl Into<String>, description: &str, details: Vec<Detail>) -> ActionSummary {
    ActionSummary {
        title: title.into(),
        description: description.to_owned(),
        details,
    }
}

fn pending_summary(action: &ApprovalAction) -> ActionSummary {
    match action {
        ApprovalAction::SaveWatchlist { .. } => summary(
            "Simpan ke daftar incaran",
            "Area ini akan masuk daftar incaran setelah kamu setuju",
            Vec::new(),
        ),
        ApprovalAction::SaveProductionPlan { lines, .. } => {
            let total: u64 = lines.iter().map(|line| u64::from(line.quantity)).sum();
            summary(
                "Pakai rencana produksi",
                "Rencana produksi disimpan setelah kamu setuju",
                vec![
                    Detail::new("Menu dibuat", format!("{} menu", lines.len())),
                    Detail::new("Total", format!("{total} porsi")),
                ],
            )
        }
        ApprovalAction::DeleteDuplicateSales { sale_ids } => summary(
            format!("Hapus {} baris penjualan ganda", sale_ids.len()),
            "Baris yang dipilih akan dihapus dari catatan penjualan setelah kamu setuju",
            vec![Detail::new(
                "Baris dihapus",
                format!("{} baris", sale_ids.len()),
            )],
        ),
    }
}

impl<U: Send> ActionExecutor<U> for NotYetAvailable {
    fn describe(
        &self,
        _business_id: Uuid,
        action: &ApprovalAction,
    ) -> impl Future<Output = Result<ActionSummary, ActionFailure>> + Send {
        ready(Ok(pending_summary(action)))
    }

    fn execute(
        &self,
        _unit: &mut U,
        _actor: Actor,
        action: &ApprovalAction,
    ) -> impl Future<Output = Result<(), ActionFailure>> + Send {
        ready(Err(ActionFailure::Unavailable(action.kind())))
    }
}
