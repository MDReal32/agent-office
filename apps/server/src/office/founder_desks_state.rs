use std::collections::HashMap;

use tokio::task::JoinHandle;

/// How many event streams each founder has open, and the timers of those about to be counted away.
#[derive(Debug, Default)]
pub struct FounderDesksState {
    pub open_streams: HashMap<String, usize>,
    pub leaving: HashMap<String, JoinHandle<()>>,
}
