#![cfg(feature = "integration")]

use pandu_testkit::{TestValkey, start_valkey};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
};

async fn send(valkey: &TestValkey, command: &str) -> String {
    let mut stream = TcpStream::connect((valkey.host.as_str(), valkey.port))
        .await
        .expect("valkey accepts connections");
    stream
        .write_all(command.as_bytes())
        .await
        .expect("command is written");
    let mut buffer = [0_u8; 128];
    let read = stream.read(&mut buffer).await.expect("reply is read");
    String::from_utf8_lossy(&buffer[..read]).into_owned()
}

#[tokio::test]
async fn answers_ping() {
    let valkey = start_valkey().await.expect("valkey container starts");
    assert_eq!(send(&valkey, "PING\r\n").await, "+PONG\r\n");
}

#[tokio::test]
async fn exposes_a_redis_url_for_the_mapped_port() {
    let valkey = start_valkey().await.expect("valkey container starts");
    assert_eq!(
        valkey.url,
        format!("redis://{}:{}", valkey.host, valkey.port)
    );
}

#[tokio::test]
async fn rejects_an_unknown_command() {
    let valkey = start_valkey().await.expect("valkey container starts");
    assert!(send(&valkey, "NOPE\r\n").await.starts_with("-ERR"));
}

#[tokio::test]
async fn refuses_connections_after_it_is_stopped() {
    let valkey = start_valkey().await.expect("valkey container starts");
    valkey.stop().await.expect("container stops");
    assert!(
        TcpStream::connect((valkey.host.as_str(), valkey.port))
            .await
            .is_err()
    );
}
