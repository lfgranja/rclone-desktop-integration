use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::atomic::AtomicU64;
use std::sync::Arc;

use rclone_domain::service::{BatchCoalescer, RetryPolicy, StatusService};
use rclone_domain::{ManagedPath, PathStatus, StatusError, StatusSource};

/// Object-safe bridge over the RPITIT [`StatusSource`] port.
///
/// The boxed future is the minimum allocation needed to keep a concrete
/// adapter behind a single Tauri-managed state value.
pub trait ErasedStatusSource: Send + Sync {
    fn query_erased<'a>(
        &'a self,
        paths: &'a [ManagedPath],
    ) -> Pin<Box<dyn Future<Output = Result<Vec<PathStatus>, StatusError>> + Send + 'a>>;
}

impl<T: StatusSource> ErasedStatusSource for T {
    fn query_erased<'a>(
        &'a self,
        paths: &'a [ManagedPath],
    ) -> Pin<Box<dyn Future<Output = Result<Vec<PathStatus>, StatusError>> + Send + 'a>> {
        Box::pin(self.query(paths))
    }
}

struct SharedStatusSource(Arc<dyn ErasedStatusSource>);

impl StatusSource for SharedStatusSource {
    async fn query(&self, paths: &[ManagedPath]) -> Result<Vec<PathStatus>, StatusError> {
        self.0.query_erased(paths).await
    }
}

/// Shared state for the read-only status commands.
pub struct AppState {
    source: SharedStatusSource,
    classifier: rclone_domain::PathClassifier,
    coalescer: BatchCoalescer,
    policy: RetryPolicy,
    generation: Arc<AtomicU64>,
}

impl AppState {
    #[must_use]
    pub fn new(source: Arc<dyn ErasedStatusSource>, mounts: Vec<(PathBuf, String)>) -> Self {
        Self {
            source: SharedStatusSource(source),
            classifier: rclone_domain::PathClassifier::new(mounts),
            coalescer: BatchCoalescer::default(),
            policy: RetryPolicy::default(),
            generation: Arc::new(AtomicU64::new(0)),
        }
    }

    pub(crate) async fn query(&self, paths: &[ManagedPath], now: u64) -> Vec<PathStatus> {
        let service = StatusService::new_with_generation(
            &self.source,
            &self.classifier,
            self.coalescer,
            self.policy,
            Arc::clone(&self.generation),
        );
        service.query(paths, now).await.into_statuses()
    }
}
