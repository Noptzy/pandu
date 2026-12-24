use pandu_domain::area::{Profile, ScoredArea};
use serde_json::Value;

use super::area_names::resolve;
use super::tool::ToolContext;
use super::tool_error::ToolError;
use crate::watchlist::parse_profile_code;

const AREAS_KEY: &str = "kecamatan";
pub const PROFILE_KEY: &str = "jenis_usaha";
const COUNT_KEY: &str = "jumlah";
const NAME_PREVIEW: usize = 40;

pub fn names(args: &Value, max: usize) -> Result<Vec<String>, ToolError> {
    let raw = match args.get(AREAS_KEY) {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::String(name)) => vec![name.clone()],
        Some(Value::Array(items)) => items
            .iter()
            .map(|item| item.as_str().map(str::to_owned))
            .collect::<Option<Vec<_>>>()
            .ok_or_else(|| ToolError::invalid("Nama kecamatan harus berupa teks."))?,
        Some(_) => return Err(ToolError::invalid("Nama kecamatan harus berupa teks.")),
    };
    if raw.len() > max {
        return Err(ToolError::invalid(format!(
            "Paling banyak {max} kecamatan sekaligus."
        )));
    }
    Ok(raw)
}

pub fn required_names(args: &Value, max: usize) -> Result<Vec<String>, ToolError> {
    let found = names(args, max)?;
    if found.is_empty() {
        return Err(ToolError::invalid("Sebutkan nama kecamatannya."));
    }
    Ok(found)
}

pub fn profile(args: &Value, context: &ToolContext) -> Result<Profile, ToolError> {
    match args.get(PROFILE_KEY) {
        None | Some(Value::Null) => Ok(context.profile),
        Some(value) => value
            .as_str()
            .and_then(parse_profile_code)
            .ok_or_else(|| ToolError::invalid("Jenis usaha harus kopi atau makan.")),
    }
}

#[must_use]
pub fn count(args: &Value, default: usize, max: usize) -> usize {
    args.get(COUNT_KEY)
        .and_then(Value::as_u64)
        .and_then(|value| usize::try_from(value).ok())
        .map_or(default, |value| value.clamp(1, max))
}

#[must_use]
pub fn first_name(args: &Value) -> Option<String> {
    names(args, usize::MAX)
        .ok()?
        .into_iter()
        .next()
        .map(|name| name.chars().take(NAME_PREVIEW).collect())
}

pub fn resolve_all<'a>(
    names: &[String],
    board: &'a [ScoredArea],
) -> Result<Vec<&'a ScoredArea>, ToolError> {
    let mut found: Vec<&ScoredArea> = Vec::new();
    for name in names {
        let area = resolve(name, board).ok_or_else(|| {
            let shown: String = name.chars().take(NAME_PREVIEW).collect();
            ToolError::invalid(format!("Kecamatan \"{shown}\" tidak ada di Kota Bandung."))
        })?;
        if found.iter().all(|earlier| earlier.id != area.id) {
            found.push(area);
        }
    }
    Ok(found)
}
