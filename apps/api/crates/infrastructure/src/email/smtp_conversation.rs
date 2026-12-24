use pandu_domain::ports::EmailError;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;

const MAX_REPLY_LINE_BYTES: u64 = 2048;
const MAX_REPLY_LINES: usize = 64;
const CODE_DIGITS: usize = 3;

pub struct Conversation {
    stream: BufReader<TcpStream>,
}

fn unreachable(_: &std::io::Error) -> EmailError {
    EmailError::Unreachable
}

impl Conversation {
    #[must_use]
    pub fn new(stream: TcpStream) -> Self {
        Self {
            stream: BufReader::new(stream),
        }
    }

    pub async fn expect(&mut self, accepted: &[u16]) -> Result<(), EmailError> {
        let code = self.read_reply().await?;
        if accepted.contains(&code) {
            Ok(())
        } else {
            Err(EmailError::Rejected)
        }
    }

    pub async fn command(&mut self, line: &str, accepted: &[u16]) -> Result<(), EmailError> {
        self.write(&format!("{line}\r\n")).await?;
        self.expect(accepted).await
    }

    pub async fn write(&mut self, payload: &str) -> Result<(), EmailError> {
        let socket = self.stream.get_mut();
        socket
            .write_all(payload.as_bytes())
            .await
            .map_err(|error| unreachable(&error))?;
        socket.flush().await.map_err(|error| unreachable(&error))
    }

    async fn read_reply(&mut self) -> Result<u16, EmailError> {
        for _ in 0..MAX_REPLY_LINES {
            let mut line = String::new();
            let mut limited = (&mut self.stream).take(MAX_REPLY_LINE_BYTES);
            let read = limited
                .read_line(&mut line)
                .await
                .map_err(|error| unreachable(&error))?;
            if read == 0 || !line.ends_with('\n') {
                return Err(EmailError::Unreachable);
            }
            let (code, continues) = parse_reply_line(&line).ok_or(EmailError::Rejected)?;
            if !continues {
                return Ok(code);
            }
        }
        Err(EmailError::Rejected)
    }
}

fn parse_reply_line(line: &str) -> Option<(u16, bool)> {
    let code = line.get(..CODE_DIGITS)?;
    if !code.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let continues = match line.as_bytes().get(CODE_DIGITS) {
        Some(b'-') => true,
        Some(b' ' | b'\r' | b'\n') | None => false,
        Some(_) => return None,
    };
    Some((code.parse().ok()?, continues))
}
