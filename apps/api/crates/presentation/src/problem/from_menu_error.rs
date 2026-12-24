use pandu_application::menu::{MenuError, MenuQueryIssue};
use pandu_domain::menu::MenuFieldError;

use super::api_error::ApiError;
use super::details::FieldIssue;
use super::from_auth_error::storage_failure;

fn issue(location: &str, code: &str, detail: &str) -> FieldIssue {
    FieldIssue::new(location, code, detail)
}

fn field_issue(error: MenuFieldError) -> FieldIssue {
    let (location, code, detail) = match error {
        MenuFieldError::NameRequired => ("body.name", "NAME_REQUIRED", "Nama menu wajib diisi."),
        MenuFieldError::NameTooShort => {
            ("body.name", "NAME_TOO_SHORT", "Nama menu minimal 2 huruf.")
        }
        MenuFieldError::NameTooLong => (
            "body.name",
            "NAME_TOO_LONG",
            "Nama menu maksimal 80 karakter.",
        ),
        MenuFieldError::NameInvalid => (
            "body.name",
            "NAME_INVALID",
            "Nama menu hanya boleh berisi huruf dan tanda baca biasa.",
        ),
        MenuFieldError::CategoryUnknown => (
            "body.category",
            "CATEGORY_UNKNOWN",
            "Pilih kategori dari daftar.",
        ),
        MenuFieldError::PriceInvalid => (
            "body.price",
            "PRICE_INVALID",
            "Isi harga jual dengan rupiah bulat lebih dari 0.",
        ),
        MenuFieldError::CostInvalid => (
            "body.cost",
            "COST_INVALID",
            "Isi modal per porsi dengan rupiah bulat lebih dari 0.",
        ),
        MenuFieldError::CostAbovePrice => (
            "body.cost",
            "COST_ABOVE_PRICE",
            "Modal per porsi tidak boleh melebihi harga jual.",
        ),
        MenuFieldError::StockInvalid => (
            "body.stock",
            "STOCK_INVALID",
            "Isi stok dengan angka bulat 0 atau lebih.",
        ),
        MenuFieldError::ShelfLifeInvalid => (
            "body.shelfLifeDays",
            "SHELF_LIFE_INVALID",
            "Isi masa simpan minimal 1 hari.",
        ),
        MenuFieldError::UnitUnknown => ("body.unit", "UNIT_UNKNOWN", "Pilih satuan dari daftar."),
    };
    issue(location, code, detail)
}

pub fn query_issue(issue_found: MenuQueryIssue) -> FieldIssue {
    let (location, code, detail) = match issue_found {
        MenuQueryIssue::Search => (
            "query.search",
            "SEARCH_TOO_LONG",
            "Kata pencarian maksimal 100 karakter.",
        ),
        MenuQueryIssue::Category => (
            "query.category",
            "CATEGORY_UNKNOWN",
            "Pilih kategori dari daftar.",
        ),
        MenuQueryIssue::Sort => (
            "query.sort",
            "SORT_UNKNOWN",
            "Pilihan urutan tidak dikenal. Pilih urutan dari daftar.",
        ),
        MenuQueryIssue::Order => (
            "query.order",
            "ORDER_UNKNOWN",
            "Arah urutan tidak dikenal. Pilih naik atau turun.",
        ),
        MenuQueryIssue::Page(page) => return super::from_sales_error::page_issue(page),
    };
    issue(location, code, detail)
}

impl From<MenuError> for ApiError {
    fn from(error: MenuError) -> Self {
        match error {
            MenuError::InvalidInput(errors) => {
                Self::Invalid(errors.into_iter().map(field_issue).collect())
            }
            MenuError::InvalidQuery(found) => Self::invalid(query_issue(found)),
            MenuError::NotFound => Self::MenuItemNotFound,
            MenuError::NameTaken => Self::Conflict(issue(
                "body.name",
                "NAME_TAKEN",
                "Nama menu ini sudah ada di daftarmu. Pakai nama lain.",
            )),
            MenuError::Full => Self::invalid(issue(
                "body",
                "MENU_FULL",
                "Daftar menu sudah penuh (500 menu). Hapus menu yang sudah tidak dijual.",
            )),
            MenuError::Infrastructure(storage) => storage_failure(storage),
        }
    }
}
