use std::cell::Cell;

use crate::launch::wait_for_hangup::wait_for_hangup;
use crate::launch::wait_for_shutdown::wait_for_shutdown;

/// Waits until the person or the system ends a migration. Once it `is_over` the office that opened
/// listens for the same signals itself, except for its terminal closing, which ends it as ever.
pub async fn wait_for_interruption(is_over: &Cell<bool>) {
    let told = async {
        loop {
            wait_for_shutdown().await;
            if !is_over.get() {
                return;
            }
        }
    };

    tokio::select! {
        () = told => {}
        () = wait_for_hangup() => {}
    }
}
