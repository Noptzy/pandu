use uuid::Uuid;

use pandu_domain::StorageError;
use pandu_domain::ports::{Clock, TokenGenerator};
use pandu_domain::session::{Session, SessionStore, SessionToken};

pub async fn open_session(
    sessions: &impl SessionStore,
    tokens: &impl TokenGenerator,
    clock: &impl Clock,
    user_id: Uuid,
    business_id: Uuid,
) -> Result<SessionToken, StorageError> {
    let now = clock.now();
    let session = Session::start(user_id, business_id, now);
    let token = tokens.session_token();
    sessions
        .create(&token, &session, session.time_to_live(now))
        .await?;
    Ok(token)
}
