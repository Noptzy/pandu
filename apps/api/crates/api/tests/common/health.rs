use std::process::Output;

use crate::command::command;

pub fn run_health(addr: &str) -> Output {
    command(&[("PANDU_API_ADDR", Some(addr))])
        .arg("health")
        .output()
        .unwrap()
}
