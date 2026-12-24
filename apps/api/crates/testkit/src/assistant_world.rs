use std::sync::Arc;

use pandu_application::approval::ApprovalUseCases;
use pandu_application::assistant::tools::{location_tools, production_tools};
use pandu_application::assistant::{
    ApprovalGate, AreaQueries, AreaQueryService, AssistantError, AssistantUseCases, Caller,
    CatalogGate, KitchenQueries, KitchenQueryService, PrepareTurnUseCase, RunTurnUseCase,
    ToolRegistry, TurnCommand,
};
use pandu_application::auth::AuthenticatedOwner;
use pandu_domain::area::Profile;

use crate::decision_world::{DecisionPorts, decision_ports, executors};
use crate::fake_area_repository::FakeAreaRepository;
use crate::fake_clock::FakeClock;
use crate::fake_conversation_store::FakeConversationStore;
use crate::fake_model::FakeModel;
use crate::fake_rate_limiter::FakeRateLimiter;
use crate::recording_sink::RecordingSink;
use crate::seed_area_records::seed_area_records;

pub const VISITOR_ADDRESS: &str = "203.0.113.7";

#[derive(Clone)]
pub struct AssistantWorld {
    pub ports: DecisionPorts,
    pub model: FakeModel,
    pub conversations: FakeConversationStore,
    pub limiter: FakeRateLimiter,
}

#[must_use]
pub fn assistant_world(model: FakeModel) -> AssistantWorld {
    let areas = FakeAreaRepository::default()
        .with_records(Profile::Coffee, seed_area_records(Profile::Coffee))
        .with_records(Profile::Eatery, seed_area_records(Profile::Eatery));
    AssistantWorld {
        ports: DecisionPorts {
            areas,
            ..decision_ports()
        },
        model,
        conversations: FakeConversationStore::default(),
        limiter: FakeRateLimiter::default(),
    }
}

impl AssistantWorld {
    #[must_use]
    pub fn queries(&self) -> Arc<dyn AreaQueries> {
        Arc::new(AreaQueryService::new(
            self.ports.areas.clone(),
            self.ports.cache.clone(),
        ))
    }

    #[must_use]
    pub fn tools(&self) -> ToolRegistry {
        let approvals = ApprovalUseCases::new(
            self.ports.approvals.clone(),
            executors(&self.ports),
            self.ports.clock.clone(),
        );
        let gate: Arc<dyn ApprovalGate> = Arc::new(CatalogGate::new(Arc::new(approvals)));
        let locations = location_tools(&self.queries(), Arc::clone(&gate));
        production_tools(locations, &self.kitchen(), &gate)
    }

    #[must_use]
    pub fn kitchen(&self) -> Arc<dyn KitchenQueries> {
        Arc::new(KitchenQueryService::new(
            self.ports.kitchen.store.clone(),
            self.ports.kitchen.store.clone(),
            self.ports.kitchen.production.clone(),
            self.ports.kitchen.clock.clone(),
        ))
    }

    #[must_use]
    pub fn prepare(&self) -> PrepareTurnUseCase<FakeConversationStore, FakeRateLimiter, FakeClock> {
        PrepareTurnUseCase::new(
            self.conversations.clone(),
            self.limiter.clone(),
            self.ports.clock.clone(),
        )
    }

    #[must_use]
    pub fn runner(&self) -> RunTurnUseCase<FakeModel, FakeConversationStore, FakeClock> {
        RunTurnUseCase::new(
            self.model.clone(),
            self.conversations.clone(),
            self.queries(),
            self.tools(),
            self.ports.clock.clone(),
        )
    }

    #[must_use]
    pub fn catalog(
        &self,
    ) -> AssistantUseCases<FakeModel, FakeConversationStore, FakeRateLimiter, FakeClock> {
        AssistantUseCases::new(
            self.model.clone(),
            self.conversations.clone(),
            self.limiter.clone(),
            self.queries(),
            self.tools(),
            self.ports.clock.clone(),
        )
    }

    pub async fn send(
        &self,
        owner: Option<AuthenticatedOwner>,
        command: TurnCommand,
    ) -> Result<RecordingSink, AssistantError> {
        let caller = Caller {
            owner,
            address: VISITOR_ADDRESS.to_owned(),
        };
        let turn = self.prepare().execute(caller, command).await?;
        let sink = RecordingSink::default();
        self.runner().execute(&turn, &sink).await;
        Ok(sink)
    }

    pub async fn ask(&self, owner: Option<AuthenticatedOwner>, message: &str) -> RecordingSink {
        let command = TurnCommand {
            message: message.to_owned(),
            ..TurnCommand::default()
        };
        self.send(owner, command)
            .await
            .expect("the message is accepted")
    }
}
