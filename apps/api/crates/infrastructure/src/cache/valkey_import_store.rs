use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use fred::prelude::{Client, LuaInterface};
use pandu_domain::StorageError;
use pandu_domain::ports::{ImportStore, PendingImport};
use uuid::Uuid;

use super::import_codec::{decode, encode};
use super::import_scripts::{PUT_PREVIEW, RESTORE_PREVIEW, TAKE_PREVIEW};
use super::valkey_link::{bounded, millis};
use crate::auth::digest::sha256_hex;

const TOKEN_BYTES: usize = 32;

#[derive(Clone)]
pub struct ValkeyImportStore {
    client: Client,
}

#[must_use]
pub fn import_key(business_id: Uuid) -> String {
    format!("pandu:import:v1:{business_id}")
}

impl ValkeyImportStore {
    #[must_use]
    pub const fn new(client: Client) -> Self {
        Self { client }
    }

    async fn write(
        &self,
        script: &str,
        business_id: Uuid,
        token: &str,
        pending: &PendingImport,
        time_to_live: Duration,
    ) -> Result<(), StorageError> {
        let arguments = vec![
            sha256_hex(token),
            encode(pending)?,
            millis(time_to_live).to_string(),
        ];
        bounded(
            self.client
                .eval::<i64, _, _, _>(script, vec![import_key(business_id)], arguments),
        )
        .await
        .map(|_| ())
    }
}

impl ImportStore for ValkeyImportStore {
    async fn put(
        &self,
        business_id: Uuid,
        pending: &PendingImport,
        time_to_live: Duration,
    ) -> Result<String, StorageError> {
        let mut bytes = [0u8; TOKEN_BYTES];
        rand::fill(&mut bytes);
        let token = URL_SAFE_NO_PAD.encode(bytes);
        self.write(PUT_PREVIEW, business_id, &token, pending, time_to_live)
            .await?;
        Ok(token)
    }

    async fn take(
        &self,
        business_id: Uuid,
        token: &str,
    ) -> Result<Option<PendingImport>, StorageError> {
        let stored: Option<String> = bounded(self.client.eval(
            TAKE_PREVIEW,
            vec![import_key(business_id)],
            vec![sha256_hex(token)],
        ))
        .await?;
        stored.map(|payload| decode(&payload)).transpose()
    }

    async fn restore(
        &self,
        business_id: Uuid,
        token: &str,
        pending: &PendingImport,
        time_to_live: Duration,
    ) -> Result<(), StorageError> {
        self.write(RESTORE_PREVIEW, business_id, token, pending, time_to_live)
            .await
    }
}
