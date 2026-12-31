use serde::Serialize;

use super::disconnection::Disconnection;

/// What `GET /v1/disconnection` answers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DisconnectionAnswer {
    pub disconnection: Option<Disconnection>,
}
