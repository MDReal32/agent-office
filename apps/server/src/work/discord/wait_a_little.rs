use std::time::Duration;

use super::random_part::random_part;

/// Waits for `wait` and up to as long again, so offices that lost Discord together don't all come
/// back at once.
pub async fn wait_a_little(wait: Duration) {
    tokio::time::sleep(wait + wait.mul_f64(random_part())).await;
}
