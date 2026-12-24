use pandu_application::business::{BusinessError, InvalidAnswer};
use pandu_domain::business::BusinessNameError;

use super::api_error::ApiError;
use super::details::FieldIssue;
use super::from_auth_error::storage_failure;

fn issue(location: &str, code: &str, detail: &str) -> FieldIssue {
    FieldIssue::new(location, code, detail)
}

fn name_issue(error: BusinessNameError) -> FieldIssue {
    match error {
        BusinessNameError::Empty => issue("body.name", "NAME_REQUIRED", "Nama usaha wajib diisi."),
        BusinessNameError::TooFewLetters => {
            issue("body.name", "NAME_TOO_SHORT", "Nama usaha minimal 2 huruf.")
        }
        BusinessNameError::TooLong => issue(
            "body.name",
            "NAME_TOO_LONG",
            "Nama usaha maksimal 80 karakter.",
        ),
        BusinessNameError::ControlCharacter => issue(
            "body.name",
            "NAME_INVALID",
            "Nama usaha hanya boleh berisi huruf dan tanda baca biasa.",
        ),
    }
}

fn issue_for(answer: &InvalidAnswer) -> FieldIssue {
    match answer {
        InvalidAnswer::Name(error) => name_issue(*error),
        InvalidAnswer::Stage(_) => issue(
            "body.stage",
            "STAGE_UNKNOWN",
            "Pilih salah satu tahap usaha dari daftar.",
        ),
        InvalidAnswer::FnbType(_) => issue(
            "body.fnbType",
            "FNB_TYPE_UNKNOWN",
            "Pilih salah satu jenis usaha dari daftar.",
        ),
        InvalidAnswer::Customer(_) => issue(
            "body.customers",
            "CUSTOMER_UNKNOWN",
            "Pilih pelanggan utama dari daftar yang tersedia.",
        ),
        InvalidAnswer::PriceRange(_) => issue(
            "body.priceRange",
            "PRICE_RANGE_UNKNOWN",
            "Pilih salah satu kisaran harga dari daftar.",
        ),
        InvalidAnswer::TooManyCustomers => issue(
            "body.customers",
            "CUSTOMERS_TOO_MANY",
            "Pelanggan utama yang dipilih terlalu banyak.",
        ),
        InvalidAnswer::AreaOutOfRange | InvalidAnswer::UnknownArea => issue(
            "body.areaId",
            "AREA_UNKNOWN",
            "Kecamatan tidak ditemukan. Pilih kecamatan dari daftar.",
        ),
        InvalidAnswer::AreaRequired => issue(
            "body.areaId",
            "AREA_REQUIRED",
            "Pilih kecamatan tempat usahamu berada.",
        ),
        InvalidAnswer::AreaNotAllowed => issue(
            "body.areaId",
            "AREA_NOT_ALLOWED",
            "Kecamatan hanya diisi untuk usaha yang sudah berjalan.",
        ),
    }
}

impl From<BusinessError> for ApiError {
    fn from(error: BusinessError) -> Self {
        match error {
            BusinessError::InvalidInput(answers) => {
                Self::Invalid(answers.iter().map(issue_for).collect())
            }
            BusinessError::NotFound => Self::BusinessNotFound,
            BusinessError::Forbidden => Self::Forbidden,
            BusinessError::ConfirmMismatch => Self::invalid(issue(
                "body.confirmName",
                "CONFIRM_MISMATCH",
                "Nama usaha yang diketik belum sama. Ketik persis seperti nama usahamu.",
            )),
            BusinessError::Infrastructure(storage) => storage_failure(storage),
        }
    }
}
