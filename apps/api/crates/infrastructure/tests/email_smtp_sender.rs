use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use pandu_domain::ports::{EmailMessage, EmailSender};
use pandu_domain::user::Email;
use pandu_infrastructure::email::SmtpSender;
use pandu_testkit::{FakeSmtpServer, SmtpBehavior};

const FROM: &str = "noreply@pandu.local";

fn message(subject: &str, text: &str) -> EmailMessage {
    EmailMessage {
        to: Email::parse("rani@kopisenja.id").unwrap(),
        subject: subject.to_owned(),
        text: text.to_owned(),
        html: "<p>isi</p>".to_owned(),
    }
}

fn sender_for(server: &FakeSmtpServer) -> SmtpSender {
    SmtpSender::from_url(&server.url(), FROM).unwrap()
}

async fn settled(server: &FakeSmtpServer) -> pandu_testkit::Transcript {
    for _ in 0..100 {
        if let Some(transcript) = server.transcripts().into_iter().next() {
            return transcript;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("the fake server saw no conversation");
}

#[tokio::test]
async fn sends_the_full_command_sequence_and_the_message() {
    let server = FakeSmtpServer::start(SmtpBehavior::Accept).await;

    let outcome = sender_for(&server)
        .send(&message("Atur ulang kata sandi PANDU", "Halo Rani"))
        .await;

    assert_eq!(outcome, Ok(()));
    let transcript = settled(&server).await;
    assert_eq!(
        transcript.commands,
        [
            "EHLO localhost",
            "MAIL FROM:<noreply@pandu.local>",
            "RCPT TO:<rani@kopisenja.id>",
            "DATA",
            "QUIT"
        ]
    );
    let data = transcript.data.unwrap();
    assert!(data.contains("Subject: Atur ulang kata sandi PANDU\r\n"));
    assert!(data.contains("From: PANDU <noreply@pandu.local>\r\n"));
    assert!(data.contains("To: <rani@kopisenja.id>\r\n"));
    assert!(data.contains("Content-Type: text/plain; charset=utf-8"));
    assert!(data.contains("Content-Type: text/html; charset=utf-8"));
    assert!(data.contains("Halo Rani"));
}

#[tokio::test]
async fn an_indonesian_subject_with_special_characters_is_a_decodable_encoded_word() {
    let server = FakeSmtpServer::start(SmtpBehavior::Accept).await;

    sender_for(&server)
        .send(&message("Kata sandi ☕ Ñandú diubah", "isi"))
        .await
        .unwrap();

    let data = settled(&server).await.data.unwrap();
    let subject = data
        .lines()
        .find(|line| line.starts_with("Subject: "))
        .unwrap();
    let word = subject
        .strip_prefix("Subject: =?UTF-8?B?")
        .and_then(|rest| rest.strip_suffix("?="))
        .unwrap();
    let decoded = String::from_utf8(STANDARD.decode(word).unwrap()).unwrap();
    assert_eq!(decoded, "Kata sandi ☕ Ñandú diubah");
}

#[tokio::test]
async fn a_body_line_starting_with_a_dot_is_stuffed_on_the_wire_and_restored_by_the_server() {
    let server = FakeSmtpServer::start(SmtpBehavior::Accept).await;

    sender_for(&server)
        .send(&message("s", "baris satu\n.\n.rahasia\n..dua\nakhir"))
        .await
        .unwrap();

    let data = settled(&server).await.data.unwrap();
    assert!(data.contains("\r\n.\r\n.rahasia\r\n..dua\r\nakhir"));
}

#[tokio::test]
async fn non_ascii_body_text_is_escaped_so_the_wire_stays_seven_bit() {
    let server = FakeSmtpServer::start(SmtpBehavior::Accept).await;

    sender_for(&server)
        .send(&message("s", "Ñandú ☕ 🍜"))
        .await
        .unwrap();

    let data = settled(&server).await.data.unwrap();
    assert!(data.is_ascii());
    assert!(data.contains("=C3=91and=C3=BA"));
}
