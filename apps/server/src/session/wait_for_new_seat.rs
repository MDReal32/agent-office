use std::sync::Arc;

use tokio::sync::watch;

use super::lead_seat::LeadSeat;

/// Waits until the lead has another seat than the one last looked at, for ever when nobody can give it one.
pub async fn wait_for_new_seat(seats: &mut watch::Receiver<Arc<LeadSeat>>) {
    if seats.changed().await.is_err() {
        std::future::pending::<()>().await;
    }
}
