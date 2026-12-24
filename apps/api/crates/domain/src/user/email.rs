use std::hash::{Hash, Hasher};

use thiserror::Error;

pub const EMAIL_MAX_LENGTH: usize = 254;
const LOCAL_PART_MAX_LENGTH: usize = 64;
const DOMAIN_LABEL_MAX_LENGTH: usize = 63;
const TOP_LEVEL_LABEL_MIN_LENGTH: usize = 2;
const LOCAL_PART_SYMBOLS: &str = ".!#$%&'*+/=?^_`{|}~-";

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum EmailError {
    #[error("email tidak boleh kosong")]
    Empty,
    #[error("email terlalu panjang, maksimal {EMAIL_MAX_LENGTH} karakter")]
    TooLong,
    #[error("format email tidak valid")]
    Invalid,
}

#[derive(Debug, Clone)]
pub struct Email {
    given: String,
    normalized: String,
}

impl Email {
    pub fn parse(raw: &str) -> Result<Self, EmailError> {
        let given = raw.trim();
        if given.is_empty() {
            return Err(EmailError::Empty);
        }
        if given.chars().count() > EMAIL_MAX_LENGTH {
            return Err(EmailError::TooLong);
        }
        let (local_part, domain) = given.split_once('@').ok_or(EmailError::Invalid)?;
        if !is_valid_local_part(local_part) || !is_valid_domain(domain) {
            return Err(EmailError::Invalid);
        }
        Ok(Self {
            given: given.to_owned(),
            normalized: given.to_ascii_lowercase(),
        })
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.given
    }

    #[must_use]
    pub fn normalized(&self) -> &str {
        &self.normalized
    }
}

impl PartialEq for Email {
    fn eq(&self, other: &Self) -> bool {
        self.normalized == other.normalized
    }
}

impl Eq for Email {}

impl Hash for Email {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.normalized.hash(state);
    }
}

fn is_valid_local_part(local_part: &str) -> bool {
    !local_part.is_empty()
        && local_part.len() <= LOCAL_PART_MAX_LENGTH
        && !local_part.starts_with('.')
        && !local_part.ends_with('.')
        && !local_part.contains("..")
        && local_part.chars().all(|character| {
            character.is_ascii_alphanumeric() || LOCAL_PART_SYMBOLS.contains(character)
        })
}

fn is_valid_domain(domain: &str) -> bool {
    let labels: Vec<&str> = domain.split('.').collect();
    let Some(top_level) = labels.last() else {
        return false;
    };
    labels.len() >= 2
        && labels.iter().all(|label| is_valid_domain_label(label))
        && top_level.len() >= TOP_LEVEL_LABEL_MIN_LENGTH
        && !top_level
            .chars()
            .all(|character| character.is_ascii_digit())
}

fn is_valid_domain_label(label: &str) -> bool {
    !label.is_empty()
        && label.len() <= DOMAIN_LABEL_MAX_LENGTH
        && !label.starts_with('-')
        && !label.ends_with('-')
        && label
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '-')
}
