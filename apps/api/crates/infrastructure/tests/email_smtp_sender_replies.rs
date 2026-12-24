use std::time::{Duration, Instant};

use pandu_domain::ports::{EmailError, EmailMessage, EmailSender};
use pandu_domain::user::Email;
use pandu_infrastructure::email::SmtpSender;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};

const GREETING: &[u8] = b"220 siap\r\n";
const OK: &[u8] = b"250 ok\r\n";
const GO_AHEAD: &[u8] = b"354 kirim\r\n";

async fn read_unit(stream: &mut BufReader<TcpStream>, body: bool) -> bool {
    let mut line = Vec::new();
    loop {
        line.clear();
        match stream.read_until(b'\n', &mut line).await {
            Ok(0) | Err(_) => return false,
            Ok(_) if !body || line == b".\r\n" => return true,
            Ok(_) => {}
        }
    }
}

async fn scripted(replies: Vec<&'static [u8]>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("smtp://{}", listener.local_addr().unwrap());
    tokio::spawn(async move {
        let (stream, _) = listener.accept().await.unwrap();
        let mut stream = BufReader::new(stream);
        let mut body = false;
        for (index, reply) in replies.iter().enumerate() {
            if index > 0 && !read_unit(&mut stream, body).await {
                return;
            }
            body = reply.starts_with(b"354");
            stream.get_mut().write_all(reply).await.unwrap();
        }
        tokio::time::sleep(Duration::from_mins(5)).await;
    });
    url
}

async fn send(replies: Vec<&'static [u8]>, deadline: Duration) -> Result<(), EmailError> {
    let message = EmailMessage {
        to: Email::parse("rani@kopisenja.id").unwrap(),
        subject: "s".to_owned(),
        text: "isi".to_owned(),
        html: "<p>isi</p>".to_owned(),
    };
    let url = scripted(replies).await;
    SmtpSender::from_url(&url, "noreply@pandu.local")
        .unwrap()
        .with_timeout(deadline)
        .send(&message)
        .await
}

const PATIENT: Duration = Duration::from_secs(5);

#[tokio::test]
async fn a_temporary_4xx_refusal_is_rejected() {
    let replies = vec![GREETING, OK, OK, b"451 4.3.0 coba lagi nanti\r\n"];

    assert_eq!(send(replies, PATIENT).await, Err(EmailError::Rejected));
}

#[tokio::test]
async fn a_message_too_big_after_the_body_is_rejected() {
    let replies = vec![
        GREETING,
        OK,
        OK,
        OK,
        GO_AHEAD,
        b"552 5.3.4 pesan terlalu besar\r\n",
    ];

    assert_eq!(send(replies, PATIENT).await, Err(EmailError::Rejected));
}

#[tokio::test]
async fn the_last_line_of_a_multi_line_reply_decides() {
    let refused = vec![GREETING, OK, b"250-oke\r\n550 ditolak\r\n" as &[u8]];
    let allowed = vec![
        GREETING,
        OK,
        b"550-hampir\r\n250 ok\r\n",
        OK,
        GO_AHEAD,
        OK,
        b"221 dah\r\n",
    ];

    assert_eq!(send(refused, PATIENT).await, Err(EmailError::Rejected));
    assert_eq!(send(allowed, PATIENT).await, Ok(()));
}

#[tokio::test]
async fn a_reply_that_is_not_utf8_is_an_error_not_a_panic() {
    let replies = vec![b"220 \xff\xfe siap\r\n" as &[u8]];

    assert_eq!(send(replies, PATIENT).await, Err(EmailError::Unreachable));
}

#[tokio::test]
async fn a_server_that_never_greets_hits_the_deadline() {
    let started = Instant::now();

    let outcome = send(Vec::new(), Duration::from_millis(300)).await;

    assert_eq!(outcome, Err(EmailError::TimedOut));
    assert!(started.elapsed() < Duration::from_secs(3));
}
