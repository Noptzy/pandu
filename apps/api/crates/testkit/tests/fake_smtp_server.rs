use std::time::Duration;

use pandu_testkit::{FakeSmtpServer, SmtpBehavior};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use tokio::time::timeout;

async fn connect(server: &FakeSmtpServer) -> BufReader<TcpStream> {
    let address = server.url().replace("smtp://", "");
    BufReader::new(TcpStream::connect(address).await.unwrap())
}

async fn line(stream: &mut BufReader<TcpStream>) -> String {
    let mut text = String::new();
    stream.read_line(&mut text).await.unwrap();
    text
}

async fn say(stream: &mut BufReader<TcpStream>, text: &str) {
    stream.get_mut().write_all(text.as_bytes()).await.unwrap();
}

#[tokio::test]
async fn a_polite_client_gets_a_normal_conversation_and_the_transcript_keeps_it() {
    let server = FakeSmtpServer::start(SmtpBehavior::Accept).await;
    let mut stream = connect(&server).await;

    assert!(line(&mut stream).await.starts_with("220"));
    say(&mut stream, "EHLO klien\r\n").await;
    assert!(line(&mut stream).await.starts_with("250-"));
    assert!(line(&mut stream).await.starts_with("250-"));
    assert!(line(&mut stream).await.starts_with("250 "));
    say(&mut stream, "MAIL FROM:<a@b.id>\r\n").await;
    assert!(line(&mut stream).await.starts_with("250"));
    say(&mut stream, "RCPT TO:<c@d.id>\r\n").await;
    assert!(line(&mut stream).await.starts_with("250"));
    say(&mut stream, "DATA\r\n").await;
    assert!(line(&mut stream).await.starts_with("354"));
    say(&mut stream, "Subject: x\r\n\r\n..titik\r\nbiasa\r\n.\r\n").await;
    assert!(line(&mut stream).await.starts_with("250"));
    say(&mut stream, "QUIT\r\n").await;
    assert!(line(&mut stream).await.starts_with("221"));
    drop(stream);
    tokio::time::sleep(Duration::from_millis(50)).await;

    let transcripts = server.transcripts();
    assert_eq!(transcripts.len(), 1);
    assert_eq!(
        transcripts[0].commands,
        [
            "EHLO klien",
            "MAIL FROM:<a@b.id>",
            "RCPT TO:<c@d.id>",
            "DATA",
            "QUIT"
        ]
    );
    assert_eq!(
        transcripts[0].data.as_deref(),
        Some("Subject: x\r\n\r\n.titik\r\nbiasa")
    );
}

#[tokio::test]
async fn the_recipient_can_be_refused() {
    let server = FakeSmtpServer::start(SmtpBehavior::RejectRecipient).await;
    let mut stream = connect(&server).await;
    line(&mut stream).await;

    say(&mut stream, "RCPT TO:<x@y.id>\r\n").await;

    assert!(line(&mut stream).await.starts_with("550"));
}

#[tokio::test]
async fn the_sender_can_be_refused() {
    let server = FakeSmtpServer::start(SmtpBehavior::RejectSender).await;
    let mut stream = connect(&server).await;
    line(&mut stream).await;

    say(&mut stream, "MAIL FROM:<x@y.id>\r\n").await;

    assert!(line(&mut stream).await.starts_with("550"));
}

#[tokio::test]
async fn the_server_can_hang_up_at_a_chosen_command() {
    let server = FakeSmtpServer::start(SmtpBehavior::HangUpAt("DATA")).await;
    let mut stream = connect(&server).await;
    line(&mut stream).await;

    say(&mut stream, "DATA\r\n").await;
    let mut rest = Vec::new();
    stream.read_to_end(&mut rest).await.unwrap();

    assert_eq!(rest.len(), 0);
}

#[tokio::test]
async fn the_server_can_go_silent_at_a_chosen_command() {
    let server = FakeSmtpServer::start(SmtpBehavior::StallAt("MAIL")).await;
    let mut stream = connect(&server).await;
    line(&mut stream).await;
    say(&mut stream, "MAIL FROM:<x@y.id>\r\n").await;

    let silence = timeout(Duration::from_millis(200), line(&mut stream)).await;

    assert!(silence.is_err());
}

#[tokio::test]
async fn the_greeting_can_be_garbage() {
    let server = FakeSmtpServer::start(SmtpBehavior::GarbageGreeting).await;
    let mut stream = connect(&server).await;

    assert_eq!(line(&mut stream).await, "hello there\r\n");
}

#[tokio::test]
async fn each_connection_gets_its_own_transcript() {
    let server = FakeSmtpServer::start(SmtpBehavior::Accept).await;
    for _ in 0..2 {
        let mut stream = connect(&server).await;
        line(&mut stream).await;
        say(&mut stream, "QUIT\r\n").await;
        line(&mut stream).await;
    }
    tokio::time::sleep(Duration::from_millis(50)).await;

    assert_eq!(server.transcripts().len(), 2);
}
