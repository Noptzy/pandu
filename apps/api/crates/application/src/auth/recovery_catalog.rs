use super::catalog::AuthFuture;
use super::commands::{ForgotPasswordCommand, ResetPasswordCommand};

pub trait RecoveryCatalog: Send + Sync {
    fn forgot_password(&self, command: ForgotPasswordCommand) -> AuthFuture<'_, ()>;

    fn reset_password(&self, command: ResetPasswordCommand) -> AuthFuture<'_, ()>;
}
