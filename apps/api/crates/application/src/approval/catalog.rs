use std::sync::Arc;

use pandu_domain::approval::{ApprovalAction, ApprovalRepository};
use pandu_domain::ports::Clock;
use uuid::Uuid;

use crate::ServiceFuture;
use crate::approval::{
    ActionExecutor, ApprovalError, ApprovalView, ApproveApprovalUseCase, ListApprovalsUseCase,
    RejectApprovalUseCase, RequestApprovalUseCase,
};
use crate::auth::AuthenticatedOwner;

pub type ApprovalFuture<'a, T> = ServiceFuture<'a, T, ApprovalError>;

pub trait ApprovalCatalog: Send + Sync {
    fn list<'a>(
        &'a self,
        owner: &'a AuthenticatedOwner,
        status: Option<&'a str>,
    ) -> ApprovalFuture<'a, Vec<ApprovalView>>;

    fn request<'a>(
        &'a self,
        owner: &'a AuthenticatedOwner,
        action: ApprovalAction,
    ) -> ApprovalFuture<'a, ApprovalView>;

    fn approve<'a>(
        &'a self,
        owner: &'a AuthenticatedOwner,
        id: Uuid,
    ) -> ApprovalFuture<'a, ApprovalView>;

    fn reject<'a>(
        &'a self,
        owner: &'a AuthenticatedOwner,
        id: Uuid,
    ) -> ApprovalFuture<'a, ApprovalView>;
}

pub struct ApprovalUseCases<R, E, C> {
    list: ListApprovalsUseCase<R>,
    request: RequestApprovalUseCase<R, Arc<E>, C>,
    approve: ApproveApprovalUseCase<R, Arc<E>, C>,
    reject: RejectApprovalUseCase<R, C>,
}

impl<R, E, C> ApprovalUseCases<R, E, C>
where
    R: ApprovalRepository + Clone,
    E: ActionExecutor<R::Unit>,
    C: Clock + Clone,
{
    pub fn new(approvals: R, executor: E, clock: C) -> Self {
        let executor = Arc::new(executor);
        Self {
            list: ListApprovalsUseCase::new(approvals.clone()),
            request: RequestApprovalUseCase::new(
                approvals.clone(),
                Arc::clone(&executor),
                clock.clone(),
            ),
            approve: ApproveApprovalUseCase::new(approvals.clone(), executor, clock.clone()),
            reject: RejectApprovalUseCase::new(approvals, clock),
        }
    }
}

impl<R, E, C> ApprovalCatalog for ApprovalUseCases<R, E, C>
where
    R: ApprovalRepository,
    E: ActionExecutor<R::Unit>,
    C: Clock,
{
    fn list<'a>(
        &'a self,
        owner: &'a AuthenticatedOwner,
        status: Option<&'a str>,
    ) -> ApprovalFuture<'a, Vec<ApprovalView>> {
        Box::pin(self.list.execute(owner, status))
    }

    fn request<'a>(
        &'a self,
        owner: &'a AuthenticatedOwner,
        action: ApprovalAction,
    ) -> ApprovalFuture<'a, ApprovalView> {
        Box::pin(self.request.execute(owner, action))
    }

    fn approve<'a>(
        &'a self,
        owner: &'a AuthenticatedOwner,
        id: Uuid,
    ) -> ApprovalFuture<'a, ApprovalView> {
        Box::pin(self.approve.execute(owner, id))
    }

    fn reject<'a>(
        &'a self,
        owner: &'a AuthenticatedOwner,
        id: Uuid,
    ) -> ApprovalFuture<'a, ApprovalView> {
        Box::pin(self.reject.execute(owner, id))
    }
}
