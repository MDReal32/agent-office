use std::collections::HashSet;
use std::sync::{Arc, Mutex, PoisonError};

/// The agents whose pull request is being written and opened now, which takes minutes, so saving the
/// same agent again meanwhile doesn't open a second one.
#[derive(Debug, Clone, Default)]
pub struct HiresUnderWay {
    agent_ids: Arc<Mutex<HashSet<String>>>,
}

/// Keeps an agent under way until it is dropped.
#[derive(Debug)]
pub struct HireUnderWay {
    agent_id: String,
    hires: HiresUnderWay,
}

impl HiresUnderWay {
    /// Marks the agent as under way, or None when it is already.
    pub fn start(&self, agent_id: &str) -> Option<HireUnderWay> {
        let mut agent_ids = self.agent_ids.lock().unwrap_or_else(PoisonError::into_inner);

        agent_ids.insert(agent_id.to_owned()).then(|| HireUnderWay {
            agent_id: agent_id.to_owned(),
            hires: self.clone(),
        })
    }
}

impl Drop for HireUnderWay {
    fn drop(&mut self) {
        self.hires
            .agent_ids
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&self.agent_id);
    }
}
