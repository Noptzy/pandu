use std::pin::Pin;

use pandu_domain::approval::ApprovalAction;

use crate::approval::{ApprovalError, ApprovalView};
use crate::auth::owner::AuthenticatedOwner;

pub type GateFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, ApprovalError>> + Send + 'a>>;

pub trait ApprovalGate: Send + Sync {
    fn pending<'a>(&'a self, owner: &'a AuthenticatedOwner) -> GateFuture<'a, Vec<ApprovalView>>;

    fn request<'a>(
        &'a self,
        owner: &'a AuthenticatedOwner,
        action: ApprovalAction,
    ) -> GateFuture<'a, ApprovalView>;
}
