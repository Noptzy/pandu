use serde::Deserialize;

use super::area_id::parse_area_id;
use crate::problem::{ApiError, FieldIssue};

const PROFILE_LOCATION: &str = "query.profile";
const IDS_LOCATION: &str = "query.ids";
const IDS_SEPARATOR: char = ',';

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfileQuery {
    profile: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompareQuery {
    ids: Option<String>,
    profile: Option<String>,
}

pub struct CompareRequest {
    pub ids: Vec<i16>,
    pub profile: String,
}

fn missing_profile() -> FieldIssue {
    FieldIssue::new(
        PROFILE_LOCATION,
        "REQUIRED",
        "Jenis usaha wajib diisi, misalnya profile=coffee.",
    )
}

fn missing_ids() -> FieldIssue {
    FieldIssue::new(
        IDS_LOCATION,
        "REQUIRED",
        "Nomor area wajib diisi, misalnya ids=1,12,6.",
    )
}

fn parse_ids(raw: &str) -> Result<Vec<i16>, FieldIssue> {
    if raw.trim().is_empty() {
        return Ok(Vec::new());
    }
    raw.split(IDS_SEPARATOR)
        .map(|piece| parse_area_id(piece, IDS_LOCATION))
        .collect()
}

impl ProfileQuery {
    pub fn into_profile(self) -> Result<String, ApiError> {
        self.profile
            .ok_or_else(|| ApiError::invalid(missing_profile()))
    }
}

impl CompareQuery {
    pub fn into_request(self) -> Result<CompareRequest, ApiError> {
        let ids = self
            .ids
            .ok_or_else(missing_ids)
            .and_then(|raw| parse_ids(&raw));
        let profile = self.profile.ok_or_else(missing_profile);
        match (ids, profile) {
            (Ok(ids), Ok(profile)) => Ok(CompareRequest { ids, profile }),
            (ids, profile) => Err(ApiError::Invalid(
                ids.err().into_iter().chain(profile.err()).collect(),
            )),
        }
    }
}
