use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use pandu_domain::ports::TokenGenerator;
use pandu_domain::session::SessionToken;
use pandu_domain::user::ResetToken;

pub const TOKEN_BYTES: usize = 32;

#[derive(Debug, Clone, Copy, Default)]
pub struct OsTokenGenerator;

fn random_token() -> String {
    let mut bytes = [0u8; TOKEN_BYTES];
    rand::fill(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}

impl TokenGenerator for OsTokenGenerator {
    fn session_token(&self) -> SessionToken {
        SessionToken::new(random_token())
    }

    fn reset_token(&self) -> ResetToken {
        ResetToken::new(random_token())
    }
}
