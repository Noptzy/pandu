use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::task::JoinHandle;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SmtpBehavior {
    Accept,
    RejectRecipient,
    RejectSender,
    HangUpAt(&'static str),
    StallAt(&'static str),
    GarbageGreeting,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Transcript {
    pub commands: Vec<String>,
    pub data: Option<String>,
}

pub struct FakeSmtpServer {
    address: SocketAddr,
    transcripts: Arc<Mutex<Vec<Transcript>>>,
    task: JoinHandle<()>,
}

const STALL: Duration = Duration::from_secs(3600);

impl FakeSmtpServer {
    pub async fn start(behavior: SmtpBehavior) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("a free port");
        let address = listener.local_addr().expect("a local address");
        let transcripts = Arc::new(Mutex::new(Vec::new()));
        let recorded = Arc::clone(&transcripts);
        let task = tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                let recorded = Arc::clone(&recorded);
                tokio::spawn(async move {
                    let transcript = converse(stream, behavior).await;
                    recorded.lock().expect("transcripts lock").push(transcript);
                });
            }
        });
        Self {
            address,
            transcripts,
            task,
        }
    }

    #[must_use]
    pub fn url(&self) -> String {
        format!("smtp://{}", self.address)
    }

    #[must_use]
    pub fn transcripts(&self) -> Vec<Transcript> {
        self.transcripts.lock().expect("transcripts lock").clone()
    }
}

impl Drop for FakeSmtpServer {
    fn drop(&mut self) {
        self.task.abort();
    }
}

async fn reply(stream: &mut BufReader<TcpStream>, text: &str) -> bool {
    stream.get_mut().write_all(text.as_bytes()).await.is_ok()
}

async fn read_line(stream: &mut BufReader<TcpStream>) -> Option<String> {
    let mut line = String::new();
    match stream.read_line(&mut line).await {
        Ok(0) | Err(_) => None,
        Ok(_) => Some(line.trim_end_matches(['\r', '\n']).to_owned()),
    }
}

async fn read_data(stream: &mut BufReader<TcpStream>) -> Option<String> {
    let mut lines = Vec::new();
    loop {
        let line = read_line(stream).await?;
        if line == "." {
            return Some(lines.join("\r\n"));
        }
        lines.push(line.strip_prefix('.').map_or(line.clone(), str::to_owned));
    }
}

async fn converse(stream: TcpStream, behavior: SmtpBehavior) -> Transcript {
    let mut stream = BufReader::new(stream);
    let mut transcript = Transcript::default();
    let greeting = if behavior == SmtpBehavior::GarbageGreeting {
        "hello there\r\n"
    } else {
        "220 fake.smtp ESMTP ready\r\n"
    };
    if !reply(&mut stream, greeting).await {
        return transcript;
    }
    while let Some(line) = read_line(&mut stream).await {
        transcript.commands.push(line.clone());
        let verb = line
            .split([' ', ':'])
            .next()
            .unwrap_or_default()
            .to_uppercase();
        if let SmtpBehavior::HangUpAt(at) = behavior
            && at == verb
        {
            return transcript;
        }
        if let SmtpBehavior::StallAt(at) = behavior
            && at == verb
        {
            tokio::time::sleep(STALL).await;
        }
        let answer = match (verb.as_str(), behavior) {
            ("EHLO", _) => "250-fake.smtp\r\n250-8BITMIME\r\n250 SIZE 1000000\r\n",
            ("MAIL", SmtpBehavior::RejectSender) => "550 5.7.1 sender refused\r\n",
            ("RCPT", SmtpBehavior::RejectRecipient) => "550 5.1.1 user unknown\r\n",
            ("DATA", _) => "354 end with <CRLF>.<CRLF>\r\n",
            ("QUIT", _) => "221 bye\r\n",
            _ => "250 ok\r\n",
        };
        if !reply(&mut stream, answer).await {
            break;
        }
        if verb == "DATA" {
            transcript.data = read_data(&mut stream).await;
            if !reply(&mut stream, "250 queued\r\n").await {
                break;
            }
        }
        if verb == "QUIT" {
            break;
        }
    }
    transcript
}
