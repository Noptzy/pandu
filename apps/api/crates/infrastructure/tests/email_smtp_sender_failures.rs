use std::time::{Duration, Instant};

use pandu_domain::ports::{EmailError, EmailMessage, EmailSender};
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
async fn a_refused_recipient_is_rejected_and_no_data_is_sent() {
    let server = FakeSmtpServer::start(SmtpBehavior::RejectRecipient).await;

    let outcome = sender_for(&server).send(&message("s", "isi")).await;

    assert_eq!(outcome, Err(EmailError::Rejected));
    let transcript = settled(&server).await;
    assert!(!transcript.commands.contains(&"DATA".to_owned()));
    assert_eq!(transcript.data, None);
}

#[tokio::test]
async fn a_refused_sender_is_rejected() {
    let server = FakeSmtpServer::start(SmtpBehavior::RejectSender).await;

    let outcome = sender_for(&server).send(&message("s", "isi")).await;

    assert_eq!(outcome, Err(EmailError::Rejected));
}

#[tokio::test]
async fn a_server_that_hangs_up_mid_conversation_is_unreachable() {
    for command in ["MAIL", "RCPT", "DATA"] {
        let server = FakeSmtpServer::start(SmtpBehavior::HangUpAt(command)).await;

        let outcome = sender_for(&server).send(&message("s", "isi")).await;

        assert_eq!(outcome, Err(EmailError::Unreachable), "{command}");
    }
}

#[tokio::test]
async fn a_server_that_goes_silent_hits_the_deadline_and_not_a_moment_later() {
    let server = FakeSmtpServer::start(SmtpBehavior::StallAt("RCPT")).await;
    let sender = sender_for(&server).with_timeout(Duration::from_millis(300));
    let started = Instant::now();

    let outcome = sender.send(&message("s", "isi")).await;

    assert_eq!(outcome, Err(EmailError::TimedOut));
    assert!(started.elapsed() < Duration::from_secs(3));
}

#[tokio::test]
async fn a_greeting_that_is_not_smtp_is_rejected() {
    let server = FakeSmtpServer::start(SmtpBehavior::GarbageGreeting).await;

    let outcome = sender_for(&server).send(&message("s", "isi")).await;

    assert_eq!(outcome, Err(EmailError::Rejected));
}

#[tokio::test]
async fn nobody_listening_is_unreachable() {
    let closed = {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        listener.local_addr().unwrap()
    };
    let sender = SmtpSender::from_url(&format!("smtp://{closed}"), FROM).unwrap();

    let outcome = sender.send(&message("s", "isi")).await;

    assert_eq!(outcome, Err(EmailError::Unreachable));
}

#[test]
fn the_default_deadline_is_ten_seconds() {
    assert_eq!(
        pandu_infrastructure::email::smtp_sender::SEND_TIMEOUT,
        Duration::from_secs(10)
    );
}

#[test]
fn a_url_that_is_not_smtp_makes_no_sender() {
    assert!(SmtpSender::from_url("http://mail:25", FROM).is_none());
    assert!(SmtpSender::from_url("smtp://", FROM).is_none());
}

#[tokio::test]
async fn consecutive_sends_each_open_their_own_conversation() {
    let server = FakeSmtpServer::start(SmtpBehavior::Accept).await;
    let sender = sender_for(&server);

    sender.send(&message("satu", "a")).await.unwrap();
    sender.send(&message("dua", "b")).await.unwrap();
    tokio::time::sleep(Duration::from_millis(100)).await;

    assert_eq!(server.transcripts().len(), 2);
}
