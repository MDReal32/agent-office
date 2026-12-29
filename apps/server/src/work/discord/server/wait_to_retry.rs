use std::time::Duration;

use super::constants::PREPARE_RETRY_LIMIT;
use crate::work::discord::send_error::SendError;

/// How long to wait before the next try at the server: as long as Discord asked for, or else `retry`,
/// which doubles each time up to a limit.
pub fn wait_to_retry(error: &SendError, retry: &mut Duration) -> Duration {
    if let SendError::NotBefore { wait, .. } = error {
        return *wait;
    }
    let wait = *retry;
    *retry = (*retry * 2).min(PREPARE_RETRY_LIMIT);

    wait
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::wait_to_retry;
    use crate::work::discord::send_error::SendError;
    use crate::work::discord::server::constants::PREPARE_RETRY_LIMIT;

    #[test]
    fn waits_as_asked_or_twice_as_long_each_time() {
        let mut retry = Duration::from_secs(5);
        let busy = SendError::NotBefore {
            wait: Duration::from_secs(2),
            reason: "too many requests".to_owned(),
        };
        let away = SendError::Unreachable("no answer".to_owned());

        assert_eq!(wait_to_retry(&busy, &mut retry), Duration::from_secs(2));
        assert_eq!(wait_to_retry(&away, &mut retry), Duration::from_secs(5));
        assert_eq!(wait_to_retry(&away, &mut retry), Duration::from_secs(10));

        retry = PREPARE_RETRY_LIMIT;
        assert_eq!(wait_to_retry(&away, &mut retry), PREPARE_RETRY_LIMIT);
        assert_eq!(retry, PREPARE_RETRY_LIMIT);
    }
}
