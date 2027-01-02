use std::fmt;
use std::sync::{Arc, Mutex, PoisonError, Weak};

use crate::claude::agent_session::AgentSession;

/// The office's sessions whose Claude Code runs now, held without keeping any of them alive.
#[derive(Clone, Default)]
pub struct RunningSessions {
    sessions: Arc<Mutex<Vec<Weak<dyn AgentSession>>>>,
}

impl RunningSessions {
    pub fn note(&self, session: &Arc<dyn AgentSession>) {
        let mut sessions = self.sessions.lock().unwrap_or_else(PoisonError::into_inner);
        sessions.retain(|session| session.strong_count() > 0);
        sessions.push(Arc::downgrade(session));
    }

    /// One session that still runs, to ask something no conversation is needed for.
    pub fn any(&self) -> Option<Arc<dyn AgentSession>> {
        self.sessions
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .find_map(Weak::upgrade)
    }
}

impl fmt::Debug for RunningSessions {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("RunningSessions")
    }
}
