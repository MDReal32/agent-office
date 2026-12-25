use std::time::{Duration, Instant};

pub async fn until(what: &str, is_done: impl Fn() -> bool) {
    let started = Instant::now();
    while !is_done() {
        assert!(
            started.elapsed() < Duration::from_secs(40),
            "still waiting until {what}"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}
