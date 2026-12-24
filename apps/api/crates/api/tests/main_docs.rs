#![cfg(feature = "integration")]

#[path = "common/command.rs"]
mod command;
#[path = "common/free_addr.rs"]
mod free_addr;
#[path = "common/health.rs"]
mod health;
#[path = "common/serving.rs"]
mod serving;

use std::{
    io::{Read, Write},
    net::TcpStream,
};

use free_addr::free_addr;
use pandu_testkit::{start_postgres, start_valkey};
use serving::{start_server, stop, wait_until_healthy};

fn status_of(addr: &str, path: &str) -> u16 {
    let mut stream = TcpStream::connect(addr).unwrap();
    stream
        .write_all(
            format!("GET {path} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n").as_bytes(),
        )
        .unwrap();
    let mut answer = Vec::new();
    stream.read_to_end(&mut answer).unwrap();
    String::from_utf8_lossy(&answer)
        .split_whitespace()
        .nth(1)
        .and_then(|code| code.parse().ok())
        .unwrap_or_default()
}

async fn docs_statuses(flag: &'static str) -> (bool, u16, u16) {
    let postgres = start_postgres().await.expect("postgres starts");
    let valkey = start_valkey().await.expect("valkey starts");
    tokio::task::spawn_blocking(move || {
        let addr = free_addr();
        let server = start_server(&[
            ("PANDU_API_ADDR", Some(&addr)),
            ("PANDU_EXPOSE_DOCS", Some(flag)),
            ("DATABASE_URL", Some(&postgres.url)),
            ("VALKEY_URL", Some(&valkey.url)),
        ]);
        let healthy = wait_until_healthy(&addr);
        let docs = status_of(&addr, "/api/docs");
        let document = status_of(&addr, "/api/openapi.json");
        stop(server);
        (healthy, docs, document)
    })
    .await
    .unwrap()
}

#[tokio::test]
async fn server_exposes_docs_and_document_when_the_flag_is_true() {
    assert_eq!(docs_statuses("true").await, (true, 200, 200));
}

#[tokio::test]
async fn server_hides_docs_and_document_when_the_flag_is_false() {
    assert_eq!(docs_statuses("false").await, (true, 404, 404));
}
