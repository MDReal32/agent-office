use std::fmt;
use std::sync::Arc;

/// Tells the time in whole seconds since 1970: the computer's when the office runs, a made-up one in
/// the tests.
#[derive(Clone)]
pub struct Clock {
    now: Arc<dyn Fn() -> i64 + Send + Sync>,
}

impl Clock {
    pub fn new(now: impl Fn() -> i64 + Send + Sync + 'static) -> Self {
        Self { now: Arc::new(now) }
    }

    pub fn now(&self) -> i64 {
        (self.now)()
    }
}

impl Default for Clock {
    fn default() -> Self {
        Self::new(|| jiff::Timestamp::now().as_second())
    }
}

impl fmt::Debug for Clock {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Clock")
    }
}
