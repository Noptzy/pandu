use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::Mutex;
use tokio::time::Instant;

use super::static_document::StaticDocument;
use crate::problem::ApiError;

pub const STALE_RETRY_AFTER: Duration = Duration::from_secs(30);

struct Built {
    document: Arc<StaticDocument>,
    expires_at: Instant,
}

#[derive(Default)]
pub struct DocumentSlot {
    built: Mutex<Option<Built>>,
}

impl DocumentSlot {
    pub async fn get_or_build<Build, Building>(
        &self,
        time_to_live: Duration,
        build: Build,
    ) -> Result<Arc<StaticDocument>, ApiError>
    where
        Build: FnOnce() -> Building,
        Building: Future<Output = Result<StaticDocument, ApiError>>,
    {
        let mut current = self.built.lock().await;
        if let Some(fresh) = current
            .as_ref()
            .filter(|found| Instant::now() < found.expires_at)
        {
            return Ok(Arc::clone(&fresh.document));
        }
        match build().await {
            Ok(document) => {
                let document = Arc::new(document);
                *current = Some(Built {
                    document: Arc::clone(&document),
                    expires_at: Instant::now() + time_to_live,
                });
                Ok(document)
            }
            Err(error) => {
                let Some(stale) = current.as_mut() else {
                    return Err(error);
                };
                tracing::warn!(?error, "serving the previous map document");
                stale.expires_at = Instant::now() + time_to_live.min(STALE_RETRY_AFTER);
                Ok(Arc::clone(&stale.document))
            }
        }
    }
}
