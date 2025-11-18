use tokio::sync::mpsc;
use sea_orm::DatabaseConnection;
use crate::types::SentryEvent;

/// Event processing worker
pub fn start_workers(
    _db: DatabaseConnection,
    mut rx: mpsc::Receiver<SentryEvent>,
    _worker_count: usize,
) {
    // TODO: Implement worker pool that processes events from the channel
    // For now, just consume events to prevent blocking
    tokio::spawn(async move {
        while let Some(event) = rx.recv().await {
            // TODO: Process event
            tracing::debug!("Received event: {:?}", event.event_id);
        }
    });
}
