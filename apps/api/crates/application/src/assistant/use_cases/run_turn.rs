use std::sync::Arc;

use pandu_domain::area::Profile;
use pandu_domain::conversation::{AnswerMode, ConversationRepository, NewTurn};
use pandu_domain::ports::Clock;
use uuid::Uuid;

use super::prepare_turn::Turn;
use crate::assistant::area_queries::AreaQueries;
use crate::assistant::events::{AssistantEvent, SignInPrompt};
use crate::assistant::instruction::instruction;
use crate::assistant::intent::{asks_to_save, stated_profile};
use crate::assistant::model::{ModelClient, ModelError, ModelMessage};
use crate::assistant::model_loop::{LoopOutcome, run_model};
use crate::assistant::phrases::{
    DATA_UNREACHABLE, SIGN_IN_TEXT, SIGN_IN_TITLE, STEP_LIMIT, UNVERIFIED_ANSWER,
};
use crate::assistant::planner::{LocalRequest, run_local};
use crate::assistant::registry::ToolRegistry;
use crate::assistant::runner::StepRunner;
use crate::assistant::sink::EventSink;
use crate::assistant::tool::ToolContext;
use crate::assistant::tool_error::ToolError;

pub struct RunTurnUseCase<M, R, C> {
    model: M,
    conversations: R,
    queries: Arc<dyn AreaQueries>,
    tools: ToolRegistry,
    clock: C,
}

fn history(turn: &Turn) -> Vec<ModelMessage> {
    let mut messages: Vec<ModelMessage> = turn
        .history
        .iter()
        .flat_map(|past| {
            [
                ModelMessage::User(past.question.clone()),
                ModelMessage::Assistant(past.answer.clone()),
            ]
        })
        .collect();
    messages.push(ModelMessage::User(turn.message.clone()));
    messages
}

fn from_tools(answers: &[String]) -> String {
    if answers.is_empty() {
        UNVERIFIED_ANSWER.to_owned()
    } else {
        answers.join("\n\n")
    }
}

impl<M: ModelClient, R: ConversationRepository, C: Clock> RunTurnUseCase<M, R, C> {
    pub fn new(
        model: M,
        conversations: R,
        queries: Arc<dyn AreaQueries>,
        tools: ToolRegistry,
        clock: C,
    ) -> Self {
        Self {
            model,
            conversations,
            queries,
            tools,
            clock,
        }
    }

    async fn answer(
        &self,
        turn: &Turn,
        runner: &mut StepRunner<'_>,
        profile: Profile,
    ) -> Result<(String, AnswerMode), ToolError> {
        let outcome = if self.model.is_configured() {
            let rules = instruction(profile, turn.owner.is_some());
            run_model(&self.model, runner, rules, history(turn)).await
        } else {
            LoopOutcome::Failed(ModelError::NotConfigured)
        };
        match outcome {
            LoopOutcome::Answered(text) => Ok((text, AnswerMode::Model)),
            LoopOutcome::StepLimit => Ok((STEP_LIMIT.to_owned(), AnswerMode::Local)),
            LoopOutcome::Ungrounded => {
                tracing::warn!("jawaban model memuat angka di luar data");
                Ok((from_tools(&runner.gathered().answers), AnswerMode::Local))
            }
            LoopOutcome::Failed(error) => {
                if error != ModelError::NotConfigured {
                    tracing::warn!(%error, "model gagal, pindah ke mode lokal");
                }
                let request = LocalRequest {
                    message: &turn.message,
                    history: &turn.history,
                    profile: turn.profile,
                };
                let text = run_local(self.queries.as_ref(), runner, request).await?;
                Ok((text, AnswerMode::Local))
            }
        }
    }

    async fn remember(&self, turn: &Turn, runner: &StepRunner<'_>, answer: &str, mode: AnswerMode) {
        let Some(owner) = turn.owner else {
            return;
        };
        let gathered = runner.gathered();
        let record = NewTurn {
            id: Uuid::now_v7(),
            conversation_id: turn.conversation_id,
            question: turn.message.clone(),
            answer: answer.to_owned(),
            mode,
            steps: runner.stored(),
            map: gathered.map.clone(),
            production: gathered.production.clone(),
            approvals: gathered.approvals.iter().map(|view| view.id).collect(),
            created_at: self.clock.now(),
        };
        if let Err(error) = self.conversations.append(owner.business_id, &record).await {
            tracing::error!(%error, "percakapan asisten tidak tersimpan");
        }
    }

    pub async fn execute(&self, turn: &Turn, sink: &dyn EventSink) {
        sink.emit(AssistantEvent::Conversation(turn.conversation_id))
            .await;
        let profile = stated_profile(&turn.message)
            .or(turn.profile)
            .unwrap_or(Profile::Coffee);
        let context = ToolContext {
            owner: turn.owner,
            profile,
        };
        let mut runner = StepRunner::new(sink, &self.tools, context);
        let answer = self.answer(turn, &mut runner, profile).await;
        if answer.is_err() {
            runner.abandon().await;
        }
        let gathered = runner.gathered();
        if !gathered.production.is_empty() {
            sink.emit(AssistantEvent::Production(gathered.production.clone()))
                .await;
        }
        for view in &gathered.approvals {
            sink.emit(AssistantEvent::Approval(view.clone())).await;
        }
        if turn.owner.is_none() && (asks_to_save(&turn.message) || runner.tried_to_save()) {
            sink.emit(AssistantEvent::SignIn(SignInPrompt {
                title: SIGN_IN_TITLE.to_owned(),
                description: SIGN_IN_TEXT.to_owned(),
            }))
            .await;
        }
        let event = match answer {
            Ok((text, mode)) => {
                self.remember(turn, &runner, &text, mode).await;
                AssistantEvent::Answer { text, mode }
            }
            Err(error) => {
                tracing::error!(%error, "asisten tidak bisa menjawab");
                AssistantEvent::Error(DATA_UNREACHABLE.to_owned())
            }
        };
        sink.emit(event).await;
    }
}
