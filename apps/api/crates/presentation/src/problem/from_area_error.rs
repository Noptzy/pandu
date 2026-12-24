use pandu_application::area::{AreaError, InvalidInput};
use pandu_domain::area::Profile;
use pandu_domain::area::compare::{MAX_COMPARED, MIN_COMPARED};

use super::api_error::ApiError;
use super::details::FieldIssue;
use super::from_auth_error::storage_failure;

fn issue_for(input: &InvalidInput) -> FieldIssue {
    match input {
        InvalidInput::UnknownProfile(_) => FieldIssue::new(
            "query.profile",
            "UNKNOWN_PROFILE",
            format!(
                "Jenis usaha tidak dikenal. Pilih {} atau {}.",
                Profile::Coffee.as_str(),
                Profile::Eatery.as_str()
            ),
        ),
        InvalidInput::AreaCount(_) => FieldIssue::new(
            "query.ids",
            "AREA_COUNT",
            format!("Pilih {MIN_COMPARED} sampai {MAX_COMPARED} area untuk dibandingkan."),
        ),
        InvalidInput::DuplicateArea(_) => FieldIssue::new(
            "query.ids",
            "DUPLICATE_AREA",
            "Satu area tidak bisa dipilih dua kali. Pilih area yang berbeda.",
        ),
    }
}

impl From<AreaError> for ApiError {
    fn from(error: AreaError) -> Self {
        match error {
            AreaError::InvalidInput(input) => Self::invalid(issue_for(&input)),
            AreaError::NotFound(id) => Self::AreaNotFound(id),
            AreaError::Infrastructure(storage) => storage_failure(storage),
        }
    }
}
