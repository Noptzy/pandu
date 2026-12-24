#![forbid(unsafe_code)]

mod area_records;
pub mod assistant_world;
pub mod auth_server;
pub mod auth_world;
pub mod business_world;
mod decision_executors;
pub mod decision_seed;
pub mod decision_world;
mod fake_action_executor;
mod fake_approval_store;
mod fake_area_repository;
mod fake_area_shape_repository;
mod fake_auth_ports;
mod fake_business_repository;
mod fake_clock;
mod fake_conversation_store;
mod fake_email_api;
mod fake_email_outbox;
mod fake_email_sender;
mod fake_gemini_api;
mod fake_idempotency_store;
mod fake_import_store;
mod fake_kitchen_store;
mod fake_login_lockout;
mod fake_map_point_repository;
mod fake_menu_repository;
mod fake_model;
mod fake_password_hasher;
mod fake_password_reset_store;
mod fake_production_store;
mod fake_rate_limiter;
mod fake_readiness;
mod fake_recovery_ports;
mod fake_sale_queries;
mod fake_sale_repository;
mod fake_score_cache;
mod fake_services;
mod fake_session_store;
mod fake_sheet_reader;
mod fake_smtp_server;
mod fake_token_generator;
mod fake_unit;
mod fake_user_store;
mod fake_watchlist_store;
pub mod fuzz;
pub mod kitchen_seed;
pub mod kitchen_world;
mod log_capture;
mod map_fixtures;
mod offline_assistant;
mod recording_sink;
pub mod recovery_world;
mod sample_accounts;
mod seed_area_records;

#[cfg(feature = "integration")]
mod error;
#[cfg(feature = "integration")]
mod postgres;
#[cfg(feature = "integration")]
mod valkey;

pub use area_records::{THIRTY, area_record, thirty_area_records};
pub use fake_action_executor::FakeActionExecutor;
pub use fake_approval_store::FakeApprovalStore;
pub use fake_area_repository::FakeAreaRepository;
pub use fake_area_shape_repository::FakeAreaShapeRepository;
pub use fake_auth_ports::{FakeAuthPorts, fake_auth_ports};
pub use fake_clock::FakeClock;
pub use fake_conversation_store::FakeConversationStore;
pub use fake_email_api::{ApiBehavior, FakeEmailApi, LEAKY_BODY, RecordedRequest};
pub use fake_email_outbox::FakeEmailOutbox;
pub use fake_email_sender::FakeEmailSender;
pub use fake_gemini_api::{
    FakeGeminiApi, GeminiBehavior, GeminiCall, LEAKY_MODEL_BODY, gemini_text,
};
pub use fake_idempotency_store::FakeIdempotencyStore;
pub use fake_import_store::{FakeImportStore, StoredPreview};
pub use fake_kitchen_store::FakeKitchenStore;
pub use fake_login_lockout::FakeLoginLockout;
pub use fake_map_point_repository::FakeMapPointRepository;
pub use fake_model::{FakeModel, text_reply, tool_reply};
pub use fake_password_hasher::FakePasswordHasher;
pub use fake_password_reset_store::FakePasswordResetStore;
pub use fake_production_store::FakeProductionStore;
pub use fake_rate_limiter::FakeRateLimiter;
pub use fake_readiness::FakeReadiness;
pub use fake_recovery_ports::{
    FakeDelivery, FakeRecoveryPorts, FakeRecoveryUseCasePorts, PUBLIC_ORIGIN, fake_recovery_ports,
};
pub use fake_score_cache::FakeScoreCache;
pub use fake_services::{FakeServices, ORIGIN};
pub use fake_session_store::FakeSessionStore;
pub use fake_sheet_reader::{FakeSheetReader, text_table};
pub use fake_smtp_server::{FakeSmtpServer, SmtpBehavior, Transcript};
pub use fake_token_generator::FakeTokenGenerator;
pub use fake_unit::FakeUnit;
pub use fake_user_store::FakeUserStore;
pub use fake_watchlist_store::FakeWatchlistStore;
pub use log_capture::{CapturedLogs, capture_logs};
pub use map_fixtures::{
    crowd_puller, fnb_point, sample_map_points, square_shape, thirty_square_shapes,
};
pub use offline_assistant::OfflineAssistant;
pub use recording_sink::RecordingSink;
pub use sample_accounts::{SAMPLE_PASSWORD, sample_account};
pub use seed_area_records::{GoldenScore, golden_scores, seed_area_records};

#[cfg(feature = "integration")]
pub use error::TestkitError;
#[cfg(feature = "integration")]
pub use postgres::{TestPostgres, start_postgres};
#[cfg(feature = "integration")]
pub use valkey::{TestValkey, start_valkey};
