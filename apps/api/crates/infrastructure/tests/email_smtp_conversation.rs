use pandu_domain::ports::EmailError;
use pandu_infrastructure::email::smtp_conversation::Conversation;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

async fn talking_to(script: Vec<u8>) -> Conversation {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        socket.write_all(&script).await.unwrap();
        let _ = socket.shutdown().await;
    });
    Conversation::new(TcpStream::connect(address).await.unwrap())
}

#[tokio::test]
async fn an_accepted_single_line_reply_is_ok() {
    let mut talk = talking_to(b"220 ready\r\n".to_vec()).await;

    assert_eq!(talk.expect(&[220]).await, Ok(()));
}

#[tokio::test]
async fn a_multi_line_reply_is_read_to_its_last_line() {
    let mut talk =
        talking_to(b"250-satu\r\n250-dua\r\n250 tiga\r\n220 berikutnya\r\n".to_vec()).await;

    assert_eq!(talk.expect(&[250]).await, Ok(()));
    assert_eq!(talk.expect(&[220]).await, Ok(()));
}

#[tokio::test]
async fn an_unexpected_code_is_rejected() {
    let mut talk = talking_to(b"550 no\r\n".to_vec()).await;

    assert_eq!(talk.expect(&[250]).await, Err(EmailError::Rejected));
}

#[tokio::test]
async fn any_listed_code_is_accepted() {
    let mut talk = talking_to(b"251 forwarded\r\n".to_vec()).await;

    assert_eq!(talk.expect(&[250, 251]).await, Ok(()));
}

#[tokio::test]
async fn text_that_is_not_a_reply_is_rejected() {
    for script in [
        &b"halo dunia\r\n"[..],
        b"2x0 aneh\r\n",
        b"250x salah\r\n",
        b"25\r\n",
    ] {
        let mut talk = talking_to(script.to_vec()).await;

        assert_eq!(
            talk.expect(&[250]).await,
            Err(EmailError::Rejected),
            "{script:?}"
        );
    }
}

#[tokio::test]
async fn a_closed_connection_or_a_half_line_is_unreachable() {
    for script in [&b""[..], b"250 tanpa akhir baris"] {
        let mut talk = talking_to(script.to_vec()).await;

        assert_eq!(
            talk.expect(&[250]).await,
            Err(EmailError::Unreachable),
            "{script:?}"
        );
    }
}

#[tokio::test]
async fn a_reply_line_longer_than_the_cap_is_unreachable_rather_than_buffered_forever() {
    let mut script = b"250 ".to_vec();
    script.extend(vec![b'x'; 10_000]);
    script.extend(b"\r\n");
    let mut talk = talking_to(script).await;

    assert_eq!(talk.expect(&[250]).await, Err(EmailError::Unreachable));
}

#[tokio::test]
async fn an_endless_multi_line_reply_is_cut_off() {
    let script = "250-terus\r\n".repeat(200).into_bytes();
    let mut talk = talking_to(script).await;

    assert_eq!(talk.expect(&[250]).await, Err(EmailError::Rejected));
}

#[tokio::test]
async fn a_command_is_sent_with_crlf_and_its_reply_checked() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let received = tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let mut buffer = [0_u8; 64];
        let read = socket.read(&mut buffer).await.unwrap();
        socket.write_all(b"250 ok\r\n").await.unwrap();
        buffer[..read].to_vec()
    });
    let mut talk = Conversation::new(TcpStream::connect(address).await.unwrap());

    let outcome = talk.command("NOOP", &[250]).await;

    assert_eq!(outcome, Ok(()));
    assert_eq!(received.await.unwrap(), b"NOOP\r\n");
}
