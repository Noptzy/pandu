use std::time::Duration;

use tracing::{info, warn};
use uuid::Uuid;

pub fn login_failed(client: &str, user_id: Option<Uuid>) {
    let user_id = user_id.map(tracing::field::display);
    warn!(security_event = "login_failed", client, user_id);
}

pub fn login_locked(client: &str, scope: &str, duration: Duration) {
    let seconds = duration.as_secs();
    warn!(security_event = "login_locked", client, scope, seconds);
}

pub fn login_refused_while_locked(client: &str) {
    warn!(security_event = "login_refused_while_locked", client);
}

pub fn rate_limited(bucket: &str) {
    warn!(security_event = "rate_limited", bucket);
}

pub fn registered(user_id: Uuid, client: &str) {
    info!(security_event = "registered", %user_id, client);
}

pub fn logged_out(user_id: Uuid) {
    info!(security_event = "logged_out", %user_id);
}

pub fn password_reset(user_id: Uuid, client: &str) {
    info!(security_event = "password_reset", %user_id, client);
}

pub fn account_deleted(user_id: Uuid, business_id: Uuid) {
    info!(security_event = "account_deleted", %user_id, %business_id);
}
