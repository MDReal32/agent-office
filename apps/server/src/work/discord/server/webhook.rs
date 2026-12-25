use std::fmt::{self, Debug, Formatter};

/// The way for the agents to speak in a channel under their own names. Whoever has its token can.
#[derive(Clone, PartialEq, Eq)]
pub struct Webhook {
    pub id: String,
    pub token: String,
}

impl Debug for Webhook {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Webhook")
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}
