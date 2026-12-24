use std::sync::Arc;

use axum::Router;
use axum::serve::Listener;
use tokio::sync::oneshot;

use super::constants::SHUTDOWN_GRACE;
use crate::events::office_event_bus::OfficeEventBus;

/// Serves the office until `stopped` resolves, then ends the pages' event streams and gives the other
/// requests `SHUTDOWN_GRACE` to finish, so a stopped office never stays behind working unseen.
pub async fn serve_office(
    listener: impl Listener<Addr: std::fmt::Debug>,
    router: Router,
    events: Arc<OfficeEventBus>,
    stopped: impl Future<Output = ()> + Send + 'static,
) -> std::io::Result<()> {
    let (stopping, stop_started) = oneshot::channel();
    let server = axum::serve(listener, router).with_graceful_shutdown(async move {
        stopped.await;
        events.close();
        stopping.send(()).ok();
    });
    let overdue = async {
        if stop_started.await.is_err() {
            std::future::pending::<()>().await;
        }
        tokio::time::sleep(SHUTDOWN_GRACE).await;
    };

    tokio::select! {
        served = server.into_future() => served,
        () = overdue => {
            tracing::warn!("the office stopped before every request was answered");
            Ok(())
        }
    }
}
