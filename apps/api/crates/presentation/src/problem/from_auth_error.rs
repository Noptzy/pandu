use pandu_application::auth::{AuthError, Conflict, InvalidInput};
use pandu_domain::StorageError;
use pandu_domain::business::BusinessNameError;
use pandu_domain::user::{EmailError, PasswordError, PersonNameError};

use super::api_error::ApiError;
use super::details::FieldIssue;

fn issue(location: &str, code: &str, detail: &str) -> FieldIssue {
    FieldIssue::new(location, code, detail)
}

fn name_issue(error: PersonNameError) -> FieldIssue {
    match error {
        PersonNameError::Empty => issue("body.name", "NAME_REQUIRED", "Nama wajib diisi."),
        PersonNameError::TooFewLetters => {
            issue("body.name", "NAME_TOO_SHORT", "Nama minimal 2 huruf.")
        }
        PersonNameError::TooLong => {
            issue("body.name", "NAME_TOO_LONG", "Nama maksimal 80 karakter.")
        }
        PersonNameError::ControlCharacter => issue(
            "body.name",
            "NAME_INVALID",
            "Nama hanya boleh berisi huruf dan tanda baca biasa.",
        ),
    }
}

fn email_issue(error: &EmailError) -> FieldIssue {
    match error {
        EmailError::Empty => issue("body.email", "EMAIL_REQUIRED", "Email wajib diisi."),
        EmailError::TooLong => issue(
            "body.email",
            "EMAIL_TOO_LONG",
            "Email maksimal 254 karakter.",
        ),
        EmailError::Invalid => issue(
            "body.email",
            "EMAIL_INVALID",
            "Format email belum benar, contoh: nama@usahamu.id.",
        ),
    }
}

fn password_issue(error: PasswordError) -> FieldIssue {
    match error {
        PasswordError::Blank => issue(
            "body.password",
            "PASSWORD_REQUIRED",
            "Kata sandi wajib diisi.",
        ),
        PasswordError::TooShort => issue(
            "body.password",
            "PASSWORD_TOO_SHORT",
            "Kata sandi minimal 12 karakter.",
        ),
        PasswordError::TooLong => issue(
            "body.password",
            "PASSWORD_TOO_LONG",
            "Kata sandi maksimal 128 karakter.",
        ),
    }
}

fn business_name_issue(error: BusinessNameError) -> FieldIssue {
    match error {
        BusinessNameError::Empty => issue(
            "body.businessName",
            "BUSINESS_NAME_REQUIRED",
            "Nama usaha wajib diisi.",
        ),
        BusinessNameError::TooFewLetters => issue(
            "body.businessName",
            "BUSINESS_NAME_TOO_SHORT",
            "Nama usaha minimal 2 huruf.",
        ),
        BusinessNameError::TooLong => issue(
            "body.businessName",
            "BUSINESS_NAME_TOO_LONG",
            "Nama usaha maksimal 80 karakter.",
        ),
        BusinessNameError::ControlCharacter => issue(
            "body.businessName",
            "BUSINESS_NAME_INVALID",
            "Nama usaha hanya boleh berisi huruf dan tanda baca biasa.",
        ),
    }
}

fn issue_for(input: &InvalidInput) -> FieldIssue {
    match input {
        InvalidInput::Name(error) => name_issue(*error),
        InvalidInput::Email(error) => email_issue(error),
        InvalidInput::Password(error) => password_issue(*error),
        InvalidInput::BusinessName(error) => business_name_issue(*error),
    }
}

pub fn storage_failure(error: StorageError) -> ApiError {
    match error {
        StorageError::Unavailable => {
            tracing::error!("penyimpanan data tidak bisa dijangkau");
            ApiError::Unavailable
        }
        StorageError::Corrupt(reason) => {
            tracing::error!(%reason, "data tersimpan tidak valid");
            ApiError::Internal
        }
    }
}

impl From<AuthError> for ApiError {
    fn from(error: AuthError) -> Self {
        match error {
            AuthError::InvalidInput(inputs) => {
                Self::Invalid(inputs.iter().map(issue_for).collect())
            }
            AuthError::InvalidCredentials => Self::InvalidCredentials,
            AuthError::Unauthenticated => Self::Unauthenticated,
            AuthError::InvalidResetToken => Self::invalid(issue(
                "body.token",
                "RESET_TOKEN_INVALID",
                "Tautan atur ulang kata sandi sudah tidak berlaku. Minta tautan baru lewat halaman lupa kata sandi.",
            )),
            AuthError::Forbidden => Self::Forbidden,
            AuthError::Conflict(Conflict::EmailTaken) => Self::Conflict(issue(
                "body.email",
                "EMAIL_TAKEN",
                "Email ini sudah terdaftar. Masuk, atau pakai email lain.",
            )),
            AuthError::RateLimited { retry_after } => Self::RateLimited(retry_after),
            AuthError::Infrastructure(storage) => storage_failure(storage),
        }
    }
}
