use serde::Serialize;

use super::connection::Connection;

/// What `GET /v1/connection` answers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ConnectionAnswer {
    pub connection: Option<Connection>,
}
