use pandu_application::production::ProductionError;
use pandu_domain::production::WeightError;

use super::api_error::ApiError;
use super::details::FieldIssue;
use super::from_auth_error::storage_failure;

const WEIGHTS_LOCATION: &str = "body.weights";

fn issue(location: &str, code: &str, detail: &str) -> FieldIssue {
    FieldIssue::new(location, code, detail)
}

fn weight_issue(error: WeightError) -> FieldIssue {
    match error {
        WeightError::OutOfRange { criterion, .. } => issue(
            &format!("{WEIGHTS_LOCATION}.{}", criterion.code()),
            "WEIGHT_OUT_OF_RANGE",
            &format!("Bobot {} harus 0 sampai 100.", criterion.label()),
        ),
        WeightError::TotalNotOneHundred { total } => issue(
            WEIGHTS_LOCATION,
            "WEIGHT_TOTAL_INVALID",
            &format!("Total bobot harus tepat 100. Sekarang {total}."),
        ),
    }
}

impl From<ProductionError> for ApiError {
    fn from(error: ProductionError) -> Self {
        match error {
            ProductionError::Selection => Self::invalid(issue(
                "body.preset",
                "WEIGHTS_SELECTION",
                "Pilih salah satu pilihan bobot, atau isi bobot sendiri.",
            )),
            ProductionError::UnknownPreset => Self::invalid(issue(
                "body.preset",
                "PRESET_UNKNOWN",
                "Pilihan bobot tidak dikenal. Pilih dari daftar.",
            )),
            ProductionError::MissingWeight(criterion) => Self::invalid(issue(
                &format!("{WEIGHTS_LOCATION}.{}", criterion.code()),
                "WEIGHT_REQUIRED",
                &format!("Bobot {} belum diisi.", criterion.label()),
            )),
            ProductionError::InvalidWeights(weight) => Self::invalid(weight_issue(weight)),
            ProductionError::NoMenu => Self::invalid(issue(
                "body.items",
                "NO_MENU",
                "Belum ada menu untuk diproduksi. Tambahkan menu dan catat penjualannya dulu.",
            )),
            ProductionError::NothingToProduce => Self::invalid(issue(
                "body.items",
                "NOTHING_TO_PRODUCE",
                "Belum ada yang perlu diproduksi untuk besok. Catat penjualan terbaru atau periksa stok menu.",
            )),
            ProductionError::Calculation(found) => {
                tracing::error!(error = %found, "prioritas produksi gagal dihitung");
                Self::Internal
            }
            ProductionError::Infrastructure(storage) => storage_failure(storage),
        }
    }
}
