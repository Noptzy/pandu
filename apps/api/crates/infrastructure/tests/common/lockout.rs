use std::time::Duration;

use fred::prelude::Client;
use pandu_domain::ports::{FailureCounts, LoginLockout};
use pandu_domain::user::Email;
use pandu_infrastructure::auth::ValkeyLoginLockout;
use pandu_infrastructure::cache::valkey_link::connect_client;
use pandu_testkit::{TestValkey, start_valkey};

pub const MEMORY: Duration = Duration::from_hours(1);
pub const HOME: &str = "203.0.113.7";
pub const STRANGER: &str = "198.51.100.1";

pub async fn world() -> (TestValkey, Client, ValkeyLoginLockout) {
    let valkey = start_valkey().await.unwrap();
    let client = connect_client(&valkey.url).await.unwrap();
    let lockout = ValkeyLoginLockout::new(client.clone());
    (valkey, client, lockout)
}

pub fn email(text: &str) -> Email {
    Email::parse(text).unwrap()
}

pub const fn counts(client: u32, account: u32) -> FailureCounts {
    FailureCounts { client, account }
}

pub async fn fail(lockout: &ValkeyLoginLockout, address: &str, client: &str) -> FailureCounts {
    lockout
        .record_failure(&email(address), client, MEMORY)
        .await
        .unwrap()
}
