use std::num::IntErrorKind;

use crate::problem::FieldIssue;

const INVALID_ID_CODE: &str = "INVALID_ID";
const ID_OUT_OF_RANGE_CODE: &str = "ID_OUT_OF_RANGE";

fn invalid(location: &str) -> FieldIssue {
    FieldIssue::new(
        location,
        INVALID_ID_CODE,
        "Nomor area harus berupa angka bulat, misalnya 4.",
    )
}

fn out_of_range(location: &str) -> FieldIssue {
    FieldIssue::new(
        location,
        ID_OUT_OF_RANGE_CODE,
        format!("Nomor area harus antara 0 dan {}.", i16::MAX),
    )
}

pub fn parse_area_id(raw: &str, location: &str) -> Result<i16, FieldIssue> {
    match raw.trim().parse::<i16>() {
        Ok(id) if id >= 0 => Ok(id),
        Ok(_) => Err(out_of_range(location)),
        Err(error) => match error.kind() {
            IntErrorKind::PosOverflow | IntErrorKind::NegOverflow => Err(out_of_range(location)),
            _ => Err(invalid(location)),
        },
    }
}
