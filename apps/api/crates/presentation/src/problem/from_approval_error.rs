use pandu_application::approval::{ActionFailure, ApprovalError};
use pandu_domain::approval::ActionError;

use super::api_error::ApiError;
use super::details::FieldIssue;
use super::from_auth_error::storage_failure;

pub const APPROVAL_NOT_FOUND: &str =
    "Permintaan tidak ditemukan. Muat ulang daftar persetujuan lalu coba lagi.";

const ID_LOCATION: &str = "path.id";
const BODY_LOCATION: &str = "body";

fn conflict(code: &str, detail: &str) -> ApiError {
    ApiError::Conflict(FieldIssue::new(ID_LOCATION, code, detail))
}

fn action_issue(error: ActionError) -> FieldIssue {
    let (code, detail) = match error {
        ActionError::EmptyPlan => (
            "EMPTY_PLAN",
            "Rencana produksi belum punya menu untuk dibuat.",
        ),
        ActionError::ZeroQuantity => (
            "ZERO_QUANTITY",
            "Jumlah produksi tiap menu harus lebih dari nol.",
        ),
        ActionError::NoSalesSelected => (
            "NO_SALES_SELECTED",
            "Tidak ada baris penjualan ganda untuk dihapus.",
        ),
    };
    FieldIssue::new(BODY_LOCATION, code, detail)
}

fn action_failure(failure: ActionFailure) -> ApiError {
    match failure {
        ActionFailure::Unavailable(_) => conflict(
            "ACTION_UNAVAILABLE",
            "Tindakan ini belum bisa dijalankan. Permintaanmu tetap menunggu persetujuan.",
        ),
        ActionFailure::UnknownArea(_) => ApiError::invalid(FieldIssue::new(
            "body.areaId",
            "AREA_UNKNOWN",
            "Kecamatan tidak ditemukan. Pilih kecamatan dari daftar.",
        )),
        ActionFailure::MenuGone => conflict(
            "PLAN_MENU_GONE",
            "Semua menu di rencana ini sudah dihapus. Tolak permintaan ini, lalu buat rencana baru.",
        ),
        ActionFailure::Storage(storage) => storage_failure(storage),
    }
}

impl From<ApprovalError> for ApiError {
    fn from(error: ApprovalError) -> Self {
        match error {
            ApprovalError::NotFound => Self::Missing(APPROVAL_NOT_FOUND),
            ApprovalError::AlreadyDecided(_) => conflict(
                "ALREADY_DECIDED",
                "Permintaan ini sudah diputuskan. Muat ulang halaman untuk melihat hasilnya.",
            ),
            ApprovalError::UnknownStatusFilter(_) => Self::invalid(FieldIssue::new(
                "query.status",
                "UNKNOWN_STATUS",
                "Pilihan status tidak dikenal. Pilih pending atau decided.",
            )),
            ApprovalError::InvalidAction(error) => Self::invalid(action_issue(error)),
            ApprovalError::Action(failure) => action_failure(failure),
            ApprovalError::Infrastructure(storage) => storage_failure(storage),
        }
    }
}
