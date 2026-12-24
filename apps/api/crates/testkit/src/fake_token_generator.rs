use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use pandu_domain::ports::TokenGenerator;
use pandu_domain::session::SessionToken;
use pandu_domain::user::ResetToken;

#[derive(Clone, Default)]
pub struct FakeTokenGenerator {
    issued: Arc<AtomicUsize>,
    reset_issued: Arc<AtomicUsize>,
}

impl FakeTokenGenerator {
    #[must_use]
    pub fn token(number: usize) -> SessionToken {
        SessionToken::new(format!("{number:0>43}"))
    }

    #[must_use]
    pub fn reset(number: usize) -> ResetToken {
        ResetToken::new(format!("r{number:0>42}"))
    }

    #[must_use]
    pub fn issued(&self) -> usize {
        self.issued.load(Ordering::SeqCst)
    }

    #[must_use]
    pub fn reset_issued(&self) -> usize {
        self.reset_issued.load(Ordering::SeqCst)
    }
}

impl TokenGenerator for FakeTokenGenerator {
    fn session_token(&self) -> SessionToken {
        Self::token(self.issued.fetch_add(1, Ordering::SeqCst) + 1)
    }

    fn reset_token(&self) -> ResetToken {
        Self::reset(self.reset_issued.fetch_add(1, Ordering::SeqCst) + 1)
    }
}
