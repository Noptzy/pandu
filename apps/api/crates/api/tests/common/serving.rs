use std::{
    process::{Child, Stdio},
    thread::sleep,
    time::{Duration, Instant},
};

use crate::{command::command, health::run_health};

pub fn start_server(overrides: &[(&str, Option<&str>)]) -> Child {
    command(overrides)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap()
}

pub fn wait_until_healthy(addr: &str) -> bool {
    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        if run_health(addr).status.success() {
            return true;
        }
        sleep(Duration::from_millis(100));
    }
    false
}

pub fn stop(mut server: Child) {
    server.kill().unwrap();
    server.wait().unwrap();
}
