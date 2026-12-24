use crate::session::SessionToken;
use crate::user::ResetToken;

pub trait TokenGenerator: Send + Sync {
    fn session_token(&self) -> SessionToken;

    fn reset_token(&self) -> ResetToken;
}
