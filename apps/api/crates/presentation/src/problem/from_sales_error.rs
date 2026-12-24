use pandu_application::paging::PageError;
use pandu_application::sales::{ImportError, RangeIssue, SalesError};
use pandu_domain::ports::SheetError;
use pandu_domain::sales::SaleFieldError;

use super::api_error::ApiError;
use super::details::FieldIssue;
use super::from_auth_error::storage_failure;

const FILE_LOCATION: &str = "body.contentBase64";

fn issue(location: &str, code: &str, detail: &str) -> FieldIssue {
    FieldIssue::new(location, code, detail)
}

pub fn page_issue(error: PageError) -> FieldIssue {
    match error {
        PageError::Page => issue("query.page", "PAGE_INVALID", "Nomor halaman mulai dari 1."),
        PageError::Size => issue(
            "query.pageSize",
            "PAGE_SIZE_INVALID",
            "Pilih 10, 20, 50, atau 100 baris per halaman.",
        ),
        PageError::TooDeep => issue(
            "query.page",
            "PAGE_TOO_DEEP",
            "Halaman terlalu jauh. Persempit pencarian atau rentang tanggalnya.",
        ),
    }
}

fn field_issue(error: SaleFieldError) -> FieldIssue {
    let (location, code, detail) = match error {
        SaleFieldError::DateInvalid => ("body.date", "DATE_INVALID", "Pilih tanggal penjualan."),
        SaleFieldError::DateInFuture => (
            "body.date",
            "DATE_IN_FUTURE",
            "Tanggal penjualan tidak boleh di masa depan.",
        ),
        SaleFieldError::DateTooOld => (
            "body.date",
            "DATE_TOO_OLD",
            "Tanggal terlalu lama. Periksa tahunnya.",
        ),
        SaleFieldError::QuantityInvalid => (
            "body.quantity",
            "QUANTITY_INVALID",
            "Jumlah terjual harus angka bulat 1 sampai 1.000.000.",
        ),
        SaleFieldError::RevenueInvalid => (
            "body.revenue",
            "REVENUE_INVALID",
            "Pendapatan harus rupiah bulat 0 atau lebih.",
        ),
        SaleFieldError::MenuItemRequired => (
            "body.menuItemId",
            "MENU_ITEM_REQUIRED",
            "Pilih menu yang terjual.",
        ),
    };
    issue(location, code, detail)
}

fn sheet_failure(error: SheetError) -> ApiError {
    let (location, code, detail) = match error {
        SheetError::NotBase64 => (
            FILE_LOCATION,
            "FILE_UNREADABLE",
            "File tidak bisa dibaca. Pilih filenya lagi.",
        ),
        SheetError::TooLarge => (
            FILE_LOCATION,
            "FILE_TOO_LARGE",
            "File terlalu besar. Maksimal 2 MB.",
        ),
        SheetError::Unsupported => (
            "body.fileName",
            "FILE_TYPE_UNSUPPORTED",
            "Format file belum didukung. Pakai file CSV atau Excel (.xlsx).",
        ),
        SheetError::Unreadable => (
            FILE_LOCATION,
            "FILE_UNREADABLE",
            "File rusak atau tidak bisa dibuka. Simpan ulang sebagai .xlsx atau CSV.",
        ),
        SheetError::TooManyRows => (
            FILE_LOCATION,
            "FILE_TOO_MANY_ROWS",
            "Baris terlalu banyak. Maksimal 5.000 baris per file.",
        ),
        SheetError::Busy => return ApiError::Unavailable,
    };
    ApiError::invalid(issue(location, code, detail))
}

fn import_failure(error: ImportError) -> ApiError {
    match error {
        ImportError::Sheet(sheet) => sheet_failure(sheet),
        ImportError::Empty => ApiError::invalid(issue(
            FILE_LOCATION,
            "FILE_EMPTY",
            "File ini tidak berisi penjualan.",
        )),
        ImportError::MissingColumns(columns) => ApiError::invalid(issue(
            FILE_LOCATION,
            "COLUMNS_MISSING",
            &format!(
                "Kolom {} tidak ditemukan. Baris pertama harus berisi tanggal, produk, jumlah, dan pendapatan.",
                columns.join(", ")
            ),
        )),
        ImportError::UnknownToken => ApiError::invalid(issue(
            "body.token",
            "IMPORT_TOKEN_INVALID",
            "Pratinjau file sudah tidak berlaku. Unggah lagi filenya.",
        )),
    }
}

impl From<SalesError> for ApiError {
    fn from(error: SalesError) -> Self {
        match error {
            SalesError::InvalidInput(errors) => {
                Self::Invalid(errors.into_iter().map(field_issue).collect())
            }
            SalesError::InvalidRange(range) => Self::invalid(match range {
                RangeIssue::From => {
                    issue("query.from", "DATE_INVALID", "Tanggal awal tidak dikenal.")
                }
                RangeIssue::To => issue("query.to", "DATE_INVALID", "Tanggal akhir tidak dikenal."),
                RangeIssue::Order => issue(
                    "query.from",
                    "RANGE_REVERSED",
                    "Tanggal awal tidak boleh melewati tanggal akhir.",
                ),
            }),
            SalesError::InvalidPage(page) => Self::invalid(page_issue(page)),
            SalesError::NotFound => Self::SaleNotFound,
            SalesError::UnknownMenuItem => Self::invalid(issue(
                "body.menuItemId",
                "MENU_ITEM_UNKNOWN",
                "Menu ini tidak ada di daftarmu. Pilih menu dari daftar.",
            )),
            SalesError::MenuChanged => Self::Conflict(issue(
                "body.token",
                "MENU_CHANGED",
                "Daftar menu berubah sejak file dibaca. Unggah lagi filenya.",
            )),
            SalesError::NoDuplicates => Self::invalid(issue(
                "body.saleIds",
                "NO_DUPLICATES",
                "Tidak ada baris penjualan ganda untuk dihapus.",
            )),
            SalesError::Import(import) => import_failure(import),
            SalesError::Infrastructure(storage) => storage_failure(storage),
        }
    }
}
