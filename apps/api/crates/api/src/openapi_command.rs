use std::{
    io::{Write, stdout},
    process::ExitCode,
};

use pandu_presentation::openapi_json;

pub fn run() -> ExitCode {
    let document = match openapi_json() {
        Ok(document) => document,
        Err(error) => {
            eprintln!("cannot render the OpenAPI document: {error}");
            return ExitCode::FAILURE;
        }
    };
    match writeln!(stdout().lock(), "{document}") {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("cannot write the OpenAPI document: {error}");
            ExitCode::FAILURE
        }
    }
}
